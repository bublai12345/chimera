use std::time::{Duration, Instant};

use anyhow::Result;
use rayon::prelude::*;
use tokio::time::sleep;

use crate::{processing::process_block, rpc::RpcClient};
use chimera_common::{chain_listener::ChainListener, config::ConfigJson};
use chimera_db::{Read, ScyllaStorage, Storage, model::Block, wrapper::B256Wrapper};

/// Main indexer that orchestrates the block indexing process
#[derive(Clone)]
pub struct Indexer {
    // config: Config,
    rpc: RpcClient,
    chain_listener: ChainListener,
    latest_unsynced_block: u64,
    current_best_hash: Option<B256Wrapper>,
    db: ScyllaStorage,
}

impl Indexer {
    /// Create a new indexer instance
    pub async fn new(config: ConfigJson) -> Result<Self> {
        let chain_id = 1; // TODO
        let chain_config = config
            .chains
            .into_iter()
            .find(|chain| chain.chain_id == chain_id)
            .expect("Indexer can't find its chain config");

        let rpc = RpcClient::new(&chain_config.execution_node).await?;

        // Choose a scylla node to write into, other nodes will pull the changes
        let mut db = ScyllaStorage::new([chain_config.db_url[0].clone()]).await?;

        // Recover sync-realted data
        let latest_unsynced_block = Self::recover_latest_unsynced(&mut db).await?;
        tracing::info!("recovered lub is {:?}", latest_unsynced_block);
        let current_best_hash = if latest_unsynced_block == 0 {
            None
        } else {
            let latest_synced = latest_unsynced_block as i64 - 1;
            let full_block = db.get_block_by_number(latest_synced).await?;
            Some(full_block.expect("Can't find the top synced block").0.hash)
        };

        Ok(Self {
            // config,
            rpc,
            chain_listener: ChainListener::init(chain_config.execution_node).await?,
            latest_unsynced_block,
            current_best_hash,
            db,
        })
    }

    pub async fn recover_latest_unsynced(db: &mut ScyllaStorage) -> Result<u64> {
        db.recover_latest_unsynced().await
    }

    pub async fn update_latest_unsynced(&mut self, value: u64) -> Result<()> {
        self.latest_unsynced_block = value;
        self.db.update_latest_unsynced(value).await
    }

    pub async fn run(mut self) -> Result<()> {
        // There's no need to check here if there was an unhandled reorg: should it be the case,
        // the new chain is longer than the current one, so we'll get to `self.process` immediately
        loop {
            let latest_external_block = self.chain_listener.latest().await as u64;
            if latest_external_block + 1 < self.latest_unsynced_block {
                panic!("ahead of the execution client")
            } else if latest_external_block + 1 == self.latest_unsynced_block {
                sleep(Duration::from_millis(100)).await; // TODO: move the value to config OR subscribe to events from `ChainListener` instead
            } else {
                self.process(latest_external_block).await?;
            }
        }

        // This should ideally run together with the catch up
        // if let Err(err) = self.sync_up_blocks().await {
        //     warn!("sync_up_blocks exited with error: {}", err);
        // }
    }

    /// Initialize the queue with blocks to be processed (including the final one)
    async fn process(&mut self, end_block: u64) -> Result<()> {
        let cpu_limit = std::thread::available_parallelism()?.get() as u64;
        let max_batch_size = cpu_limit * 50; // TODO: make it configurable
        while self.latest_unsynced_block <= end_block {
            let latest_unsynced = self.latest_unsynced_block;

            let upper_limit = std::cmp::min(latest_unsynced + max_batch_size - 1, end_block);
            let mut db = self.db.clone();

            let instant = Instant::now();

            let results = self.rpc.fetch_data(latest_unsynced, upper_limit).await?;
            let processed_blocks = results
                .into_par_iter()
                .map(|(block_number, txs, trace, receipts)| {
                    process_block(block_number, txs, trace, receipts)
                })
                .collect::<Result<Vec<_>>>()?;

            let block_iter = processed_blocks.iter().map(|(block, ..)| block);
            match self.reorg_check(block_iter).await? {
                ReorgCheckOutcome::NoReorg => (),
                ReorgCheckOutcome::InconsistentBatch => {
                    tracing::error!("Inconsistent block batch: {:?}", processed_blocks);
                    return Ok(()); // retry
                }
                ReorgCheckOutcome::Reorg(earliest_reorged_block) => {
                    // for the sake of simplicity, we simple drop the new blocks
                    // and re-enter this function again, this can be optimized if need be
                    self.update_latest_unsynced(earliest_reorged_block).await?;
                    return Ok(());
                }
            }

            let mut total_gas_used = 0;
            for block in processed_blocks {
                let (block, transactions, gas_used, nonces, balances, code_hashes, codes) = block;
                total_gas_used += gas_used;
                db.store_block(
                    block,
                    transactions,
                    vec![],
                    nonces,
                    balances,
                    code_hashes,
                    codes,
                )
                .await?;
            }

            let elapsed = instant.elapsed();

            tracing::info!(
                "Processed blocks {} to {} in {:?} with total gas used: {}",
                latest_unsynced,
                upper_limit,
                elapsed,
                total_gas_used
            );
            tracing::info!(
                "Speed: {:.4} blocks/s",
                ((upper_limit - latest_unsynced + 1) as f64 * 1000.0) / elapsed.as_millis() as f64
            );
            tracing::info!(
                "Perf: {:.4} Mgas/s",
                (total_gas_used as f64 * 1000.0) / (elapsed.as_millis() as f64 * 1000.0 * 1000.0)
            );

            self.update_latest_unsynced(upper_limit + 1).await?;
        }

        Ok(())
    }

    // If there was a reorg, remove all the obsolete data
    // and return the earliet deleted block's number; otherwise simply return `None`
    async fn reorg_check<'a, T: Iterator<Item = &'a Block>>(
        &mut self,
        mut new_blocks: T,
    ) -> Result<ReorgCheckOutcome> {
        let first_new_block = new_blocks
            .next()
            .expect("Reorg check failed: empty block batch");

        // check batch consistency
        let mut best_hash = &first_new_block.hash;
        for block in new_blocks {
            if *best_hash != block.parent_hash {
                return Ok(ReorgCheckOutcome::InconsistentBatch);
            }
            best_hash = &block.hash;
        }

        match &self.current_best_hash {
            Some(n) if *n != first_new_block.parent_hash => {
                let mut reorg_depth = 1;
                let latest_local_block = self.latest_unsynced_block - 1;
                self.db.delete_block(latest_local_block as i64).await?;
                // check all previous blocks to find the reorg's depth
                loop {
                    let external_blocks = self
                        .rpc
                        .fetch_blocks_for_comparison(latest_local_block - reorg_depth)
                        .await?;
                    for block in external_blocks {
                        let current_block = (latest_local_block - reorg_depth) as i64;
                        let local_block = self.db.get_block_by_number(current_block).await?;
                        let local_block_hash = local_block
                            .expect("Can't find reorg depth: missing block")
                            .0
                            .hash;
                        if local_block_hash.0 == block.hash() {
                            let last_deleted_block = latest_local_block - reorg_depth + 1;
                            return Ok(ReorgCheckOutcome::Reorg(last_deleted_block));
                        } else {
                            self.db.delete_block(current_block).await?;
                            reorg_depth += 1;
                        }
                    }
                }
            }
            _ => Ok(ReorgCheckOutcome::NoReorg),
        }
    }
}

enum ReorgCheckOutcome {
    NoReorg,
    InconsistentBatch,
    Reorg(u64),
}
