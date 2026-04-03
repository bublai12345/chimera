use std::collections::HashMap;

use alloy::{
    primitives::{KECCAK256_EMPTY, keccak256},
    rpc::types::{
        Block as AlloyBlock, TransactionReceipt as AlloyTransactionReceipt,
        trace::geth::TraceResult,
    },
};
use anyhow::{Context, Result, bail};

use chimera_db::model::{Block, Transaction, from_alloy_block};

pub fn process_block(
    block_number: u64,
    block_txns: Option<AlloyBlock>,
    block_trace: Vec<TraceResult>,
    _block_receipts: Option<Vec<AlloyTransactionReceipt>>,
) -> Result<(
    Block,
    Vec<Transaction>,
    // Vec<TransactionReceipt>,
    u64,
    Vec<(i64, Vec<u8>, i64)>,
    Vec<(i64, Vec<u8>, Vec<u8>)>,
    Vec<(i64, Vec<u8>, Vec<u8>)>,
    Vec<(Vec<u8>, Vec<u8>)>,
)> {
    let (block, txns) = from_alloy_block(block_txns.context("Block is none")?); // TODO: Handle this

    let mut all_nonces = HashMap::new();
    let mut all_balances = HashMap::new();
    let mut all_code_hashes = HashMap::new();
    let mut all_codes = HashMap::new();
    let mut total_gas_used = 0u64;

    // Process traces to extract state changes
    for trace in block_trace {
        match trace {
            TraceResult::Success { result, tx_hash: _ } => {
                let result = result.try_into_pre_state_frame().unwrap();
                let diff = result.as_diff().unwrap();

                for (address, account) in diff.post.iter() {
                    // Extract nonce changes
                    if let Some(nonce) = account.nonce {
                        all_nonces.insert(address.to_vec(), nonce as i64);
                    }

                    // Extract balance changes
                    if let Some(balance) = account.balance {
                        all_balances.insert(address.to_vec(), balance.to_be_bytes_vec());
                    }

                    // Extract code changes
                    if let Some(code) = &account.code {
                        if code.is_empty() {
                            all_code_hashes.insert(address.to_vec(), KECCAK256_EMPTY.to_vec());
                        } else {
                            let code_hash = keccak256(code);
                            all_code_hashes.insert(address.to_vec(), code_hash.to_vec());
                            all_codes.insert(code_hash.to_vec(), code.to_vec());
                        }
                    }
                }
            }

            TraceResult::Error { error, tx_hash } => {
                bail!("Trace errored out due to {error} in {tx_hash:?}");
            }
        }
    }

    let all_nonces = all_nonces
        .into_iter()
        .map(|(address, nonce)| (block_number as i64, address, nonce))
        .collect();

    let all_balances = all_balances
        .into_iter()
        .map(|(address, balance)| (block_number as i64, address, balance))
        .collect();

    let all_code_hashes = all_code_hashes
        .into_iter()
        .map(|(address, code_hash)| (block_number as i64, address, code_hash))
        .collect();

    let all_codes = all_codes
        .into_iter()
        .map(|(code_hash, code)| (code_hash, code))
        .collect();

    // let receipts = block_receipts
    //     .context("Receipts are none")? // TODO: Handle this
    //     .into_iter()
    //     .map(|receipt| {
    //         total_gas_used += receipt.gas_used;
    //         from_alloy_receipt(receipt)
    //     })
    //     .collect::<Vec<_>>();

    Ok((
        block,
        txns,
        // receipts,
        total_gas_used,
        all_nonces,
        all_balances,
        all_code_hashes,
        all_codes,
    ))
}
