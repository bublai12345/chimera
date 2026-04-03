use alloy::{
    rpc::{
        client::RpcClient as AlloyRpcClient,
        types::{
            Block as AlloyBlock, TransactionReceipt as AlloyTransactionReceipt,
            trace::geth::TraceResult,
        },
    },
    transports::http::Http,
};
use anyhow::{Context, Result};
use futures::future::join_all;
use reqwest::{Client, Url};
use serde_json::json;

use chimera_common::config::ExecutionNodeConfig;

const MAX_EXPECTED_REORG_DEPTH: u64 = 10;

/// RPC client for interacting with Ethereum nodes
#[derive(Clone)]
pub struct RpcClient {
    pub inner: AlloyRpcClient,
}

impl RpcClient {
    /// Create a new RPC client
    pub async fn new(config: &ExecutionNodeConfig) -> Result<Self> {
        let rpc_url: Url = config
            .http
            .parse()
            .context("Invalid execution client http address")?;
        let client = Client::builder()
            .pool_max_idle_per_host(300)
            .build()
            .unwrap();

        let transport = Http::with_client(client, rpc_url);
        let inner = AlloyRpcClient::new(transport, true);

        Ok(Self { inner })
    }

    pub async fn fetch_data(
        &self,
        start_block: u64,
        end_block: u64, // inclusive
    ) -> Result<
        Vec<(
            u64,
            Option<AlloyBlock>,
            Vec<TraceResult>,
            Option<Vec<AlloyTransactionReceipt>>,
        )>,
    > {
        let mut batch = self.inner.new_batch();
        let trace_params = json!({
            "tracer": "prestateTracer",
            "tracerConfig": {
                "diffMode": true
            }
        });
        let capacity = (end_block - start_block + 1) as usize;

        // prepare the batch
        let mut block_waiters = Vec::with_capacity(capacity);
        let mut trace_waiters = Vec::with_capacity(capacity);
        let mut receipt_waiters = Vec::with_capacity(capacity);
        for block in start_block..=end_block {
            let block = block_hex(block);
            block_waiters.push(batch.add_call("eth_getBlockByNumber", &(&block, true))?);
            trace_waiters
                .push(batch.add_call("debug_traceBlockByNumber", &(&block, &trace_params))?);
            receipt_waiters.push(batch.add_call("eth_getBlockReceipts", &(&block,))?);
        }

        // send it and parse the responses
        batch.send().await?;
        let block_responses = join_all(block_waiters).await;
        let trace_responses = join_all(trace_waiters).await;
        let receipt_responses = join_all(receipt_waiters).await;

        // process the output
        let mut result = Vec::with_capacity(capacity);
        for (index, ((block, mut trace), receipt)) in block_responses
            .into_iter()
            .zip(trace_responses)
            .zip(receipt_responses)
            .enumerate()
        {
            let block_number = start_block + index as u64;
            if trace.is_err() && block_number == 0 {
                trace = Ok(Default::default()) // for some reason any attempt to trace the genesis block results in an error
            }
            result.push((block_number, block?, trace?, receipt?));
        }

        Ok(result)
    }

    // returns not more than MAX_EXPECTED_REORG_DEPTH blocks, the latest goes first
    pub async fn fetch_blocks_for_comparison(
        &self,
        max_block_number: u64,
    ) -> Result<Vec<AlloyBlock>> {
        let mut batch = self.inner.new_batch();
        let from = (max_block_number + 1).saturating_sub(MAX_EXPECTED_REORG_DEPTH);

        let mut waiters = Vec::with_capacity((max_block_number - from + 1) as usize);
        for block_number in (from..=max_block_number).rev() {
            waiters.push(batch.add_call("eth_getBlockNumber", &(block_hex(block_number), false))?);
        }

        batch.send().await?;
        let responses: Vec<Result<AlloyBlock, _>> = join_all(waiters).await;
        let result: Result<Vec<_>, _> = responses.into_iter().collect();
        Ok(result?)
    }
}

fn block_hex(block_number: u64) -> String {
    format!("0x{:x}", block_number)
}
