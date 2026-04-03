use alloy::{eips::BlockNumberOrTag, primitives::B256};
use anyhow::{Context, Result};
use axum::{extract, response::Response as AxumResponse};
use chimera_common::chain_listener::ChainListener;
use serde_json::Value;

use crate::{
    ReaderState,
    api::{
        MethodResponse, generate_response,
        request::{Method, Request},
    },
};
use chimera_db::Read;

pub async fn handle_request(
    extract::Path(chain_identifier): extract::Path<String>,
    extract::State(state): extract::State<ReaderState>,
    extract::Json(request): extract::Json<Value>,
) -> AxumResponse {
    let Request {
        jsonrpc,
        id,
        method,
    } = serde_json::from_value(request.clone()).expect("Failed to parse request");
    let result = execute_request(state, request, method, chain_identifier).await;
    generate_response(jsonrpc, id, result)
}

async fn resolve_block_number(
    chain_listener: &ChainListener,
    block_number: BlockNumberOrTag,
) -> Result<i64> {
    match block_number {
        BlockNumberOrTag::Number(num) => Ok(num as i64), // TODO: should excessive numbers be filtered out here?
        BlockNumberOrTag::Earliest => Ok(0),
        BlockNumberOrTag::Latest => Ok(chain_listener.latest().await),
        BlockNumberOrTag::Finalized => Ok(chain_listener.finalized().await),
        BlockNumberOrTag::Safe => Ok(chain_listener.safe().await),
        BlockNumberOrTag::Pending => unimplemented!(), // TODO: should these requests be bypassed?
    }
}

async fn execute_request(
    state: ReaderState,
    request: Value,
    method: Method,
    chain_identifier: String,
) -> Result<MethodResponse> {
    let chain = match chain_identifier.parse::<u64>() {
        Ok(chain_id) => state
            .chain
            .get(&chain_id)
            .context("ChainID not supported")?,
        Err(_) => state
            .chain
            .get(
                state
                    .chain_name
                    .get(&chain_identifier)
                    .context("ChainName not supported")?,
            )
            .unwrap(), // This ideally should never fail
    };

    if state.bypass_all || chain.bypass {
        let response = state
            .client
            .post(&chain.rpc_url)
            .json(&request)
            .send()
            .await?
            .json()
            .await?;

        return Ok(MethodResponse::Other(response));
    }

    match method {
        Method::EthGetTransactionByHash([tx_hash]) => {
            let tx_hash = B256::from(tx_hash);
            let tx = chain.storage.get_tx(tx_hash).await?;
            Ok(MethodResponse::EthGetTransactionByHash(tx.map(Into::into)))
        }

        Method::EthGetBlockByNumber(block_number, full) => {
            let block_number = resolve_block_number(&chain.listener, block_number).await?;
            let result = chain.storage.get_block_by_number(block_number).await?;
            let block = result.map(|(block, txs)| block.into_alloy_block(txs, full));
            Ok(MethodResponse::EthGetBlockByNumber(block))
        }

        _ => {
            let response = state
                .client
                .post(&chain.rpc_url)
                .json(&request)
                .send()
                .await?
                .json()
                .await?;

            Ok(MethodResponse::Other(response))
        }
    }
}
