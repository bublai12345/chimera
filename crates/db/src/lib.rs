use std::{env, sync::Arc};

use alloy::primitives::B256;
use anyhow::Result;
use charybdis::operations::{Delete, Find, Insert};
use scylla::client::{
    caching_session::CachingSession, session::Session, session_builder::SessionBuilder,
};

mod cache;
mod materialized_view;
pub mod model;
pub mod wrapper;

use crate::{
    cache::CacheManager,
    materialized_view::TransactionByHash,
    model::{Block, SyncStatus, Transaction},
};

use crate::model::TransactionReceipt;

const LATEST_UNSYNCED: &str = "latest_unsynced";

pub trait Storage {
    async fn store_block(
        &mut self,
        block: Block,
        transactions: Vec<crate::model::Transaction>,
        receipts: Vec<crate::model::TransactionReceipt>,
        nonces: Vec<(i64, Vec<u8>, i64)>,
        balances: Vec<(i64, Vec<u8>, Vec<u8>)>,
        code_hashes: Vec<(i64, Vec<u8>, Vec<u8>)>,
        codes: Vec<(Vec<u8>, Vec<u8>)>,
    ) -> Result<()>;
    async fn delete_block(&mut self, number: i64) -> Result<()>;

    async fn recover_latest_unsynced(&mut self) -> Result<u64>;
    async fn update_latest_unsynced(&mut self, new_value: u64) -> Result<()>;
}

pub trait Read {
    async fn get_tx(&self, tx_hash: B256) -> Result<Option<Transaction>>;
    async fn get_block_by_number(
        &self,
        block_number: i64,
    ) -> Result<Option<(Block, Vec<Transaction>)>>;
}

#[derive(Clone)]
pub struct ScyllaStorage {
    cached_session: Arc<CachingSession>,
}

impl ScyllaStorage {
    pub async fn new(node_addr: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Self> {
        let session: Session = SessionBuilder::new().known_nodes(node_addr).build().await?;
        // Create keyspace if it doesn't exist
        let create_keyspace = session.prepare(
            "CREATE KEYSPACE IF NOT EXISTS chimera WITH replication = {'class': 'SimpleStrategy', 'replication_factor': 3}"
        ).await?;
        session.execute_unpaged(&create_keyspace, &[]).await?;

        // Use the keyspace
        let use_keyspace = session.prepare("USE chimera").await?;
        session.execute_unpaged(&use_keyspace, &[]).await?;

        // Create tables if they don't exist
        let create_blocks_table = session
            .prepare(
                r#"CREATE TABLE IF NOT EXISTS chimera.blocks (
                hash blob,
                parent_hash blob,
                ommers_hash blob,
                beneficiary blob,
                state_root blob,
                transactions_root blob,
                receipts_root blob,
                number bigint,
                gas_used bigint,
                gas_limit bigint,
                extra_data blob,
                logs_bloom blob,
                timestamp bigint,
                difficulty blob,
                total_difficulty blob,
                base_fee_per_gas bigint,
                withdrawals_root blob,
                blob_gas_used bigint,
                excess_blob_gas bigint,
                parent_beacon_block_root blob,
                requests_hash blob,
                PRIMARY KEY (number)
            )"#,
            )
            .await?;
        session.execute_unpaged(&create_blocks_table, &[]).await?;

        let create_transactions_table = session
            .prepare(
                r#"CREATE TABLE IF NOT EXISTS chimera.transactions (
                hash blob,
                nonce bigint,
                block_hash blob,
                block_number bigint,
                transaction_index bigint,
                from_address blob,
                to_address blob,
                value blob,
                gas_price bigint,
                max_fee_per_gas bigint,
                max_priority_fee_per_gas bigint,
                gas bigint,
                input blob,
                signature_y_parity boolean,
                signature_r blob,
                signature_s blob,
                chain_id bigint,
                transaction_type smallint,
                max_fee_per_blob_gas bigint,
                blob_versioned_hashes list<blob>,
                PRIMARY KEY ((block_number), transaction_index)
            )"#,
            )
            .await?;
        session
            .execute_unpaged(&create_transactions_table, &[])
            .await?;

        let create_sync_status_table = session
            .prepare(
                r#"CREATE TABLE IF NOT EXISTS chimera.sync_status (
                    id text,
                    value bigint,
                    PRIMARY KEY (id)
                )"#,
            )
            .await?;
        session
            .execute_unpaged(&create_sync_status_table, &[])
            .await?;

        // Create materialized view for transaction hash lookup
        let create_tx_hash_mv = session.prepare(
            r#"CREATE MATERIALIZED VIEW IF NOT EXISTS chimera.transactions_by_hash AS
            SELECT hash, nonce, block_hash, block_number, transaction_index, from_address, to_address, value, gas_price, max_fee_per_gas, max_priority_fee_per_gas, gas, input, signature_y_parity, signature_r, signature_s, chain_id, transaction_type, max_fee_per_blob_gas, blob_versioned_hashes
            FROM chimera.transactions
            WHERE hash IS NOT NULL AND block_number IS NOT NULL AND transaction_index IS NOT NULL
            PRIMARY KEY ((hash), block_number, transaction_index)"#
        ).await?;
        session.execute_unpaged(&create_tx_hash_mv, &[]).await?;

        let session_cache_size = env::var("SESSION_CACHE_SIZE")
            .unwrap_or("100".to_string())
            .parse()
            .expect("SESSION_CACHE_SIZE must be a number");
        let cached_session = Arc::new(CachingSession::from(session, session_cache_size));

        let initial_status = SyncStatus {
            id: LATEST_UNSYNCED.to_string(),
            value: 0,
        };
        initial_status
            .insert_if_not_exists()
            .execute(&cached_session)
            .await?;

        Ok(ScyllaStorage { cached_session })
    }
}

impl Storage for ScyllaStorage {
    // TODO: we should store multiple blocks at once
    async fn store_block(
        &mut self,
        block: Block,
        txs: Vec<Transaction>,
        _receipts: Vec<TransactionReceipt>,
        _nonces_data: Vec<(i64, Vec<u8>, i64)>,
        _balances_data: Vec<(i64, Vec<u8>, Vec<u8>)>,
        _code_hashes_data: Vec<(i64, Vec<u8>, Vec<u8>)>,
        _codes_data: Vec<(Vec<u8>, Vec<u8>)>,
    ) -> Result<()> {
        // TODO: can we use CQL batches here?
        block.insert().execute(&self.cached_session).await?;
        for tx in txs {
            tx.insert().execute(&self.cached_session).await?;
        }
        Ok(())
    }

    // removes ALL data related to the block
    async fn delete_block(&mut self, number: i64) -> Result<()> {
        Block::delete_by_number(number)
            .execute(&self.cached_session)
            .await?;
        Transaction::delete_by_block_number(number)
            .execute(&self.cached_session)
            .await?;
        Ok(())
    }

    async fn recover_latest_unsynced(&mut self) -> Result<u64> {
        let template = SyncStatus {
            id: LATEST_UNSYNCED.to_string(),
            ..Default::default()
        };
        let result = template
            .find_by_primary_key()
            .execute(&self.cached_session)
            .await?;
        Ok(result.value as u64)
    }

    async fn update_latest_unsynced(&mut self, new_value: u64) -> Result<()> {
        let new_status = SyncStatus {
            id: LATEST_UNSYNCED.to_string(),
            value: new_value as i64,
        };
        new_status.insert().execute(&self.cached_session).await?;
        Ok(())
    }
}

impl Read for ScyllaStorage {
    async fn get_tx(&self, tx_hash: B256) -> Result<Option<Transaction>> {
        let template = TransactionByHash {
            hash: tx_hash.into(),
            ..Default::default()
        };
        let result = template
            .find_by_partition_key()
            .execute(&self.cached_session)
            .await?;
        let mut txs = result.try_collect().await?;
        #[cfg(test)]
        assert!(txs.len() < 2); // TODO: should we simply change the primary key?
        Ok(txs.pop().map(|tx| Transaction::from(tx)).into())
    }

    async fn get_block_by_number(&self, number: i64) -> Result<Option<(Block, Vec<Transaction>)>> {
        let template = Block {
            number,
            ..Default::default()
        };
        let block = template
            .maybe_find_by_primary_key()
            .execute(&self.cached_session)
            .await?;
        match block {
            None => return Ok(None),
            Some(block) => {
                let template = Transaction {
                    block_number: Some(number),
                    ..Default::default()
                };
                let txs = template
                    .find_by_partition_key()
                    .execute(&self.cached_session)
                    .await?;
                Ok(Some((block, txs.try_collect().await?)))
            }
        }
    }
}

#[derive(Clone)]
pub struct StorageManager {
    storage: ScyllaStorage,
    cache: CacheManager,
}

impl StorageManager {
    pub async fn new(storage_url: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Self> {
        let result = Ok(StorageManager {
            storage: ScyllaStorage::new(storage_url).await?,
            cache: CacheManager::init(),
        });
        result
    }
}

impl Read for StorageManager {
    async fn get_tx(&self, tx_hash: B256) -> Result<Option<Transaction>> {
        if let Some(tx) = self.cache.get_tx(&tx_hash).await? {
            return Ok(Some(tx));
        } else {
            let tx = self.storage.get_tx(tx_hash).await?;
            if let Some(tx) = &tx {
                self.cache.cache_tx(tx).await?;
            }
            Ok(tx)
        }
    }

    async fn get_block_by_number(
        &self,
        block_number: i64,
    ) -> Result<Option<(Block, Vec<Transaction>)>> {
        if let Some(block) = self.cache.get_block_by_num(block_number).await? {
            return Ok(Some(block));
        } else {
            let block = self.storage.get_block_by_number(block_number).await?;
            if let Some(block) = &block {
                self.cache.cache_block_by_num(block).await?;
            }
            Ok(block)
        }
    }
}
