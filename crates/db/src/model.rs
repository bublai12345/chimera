use std::collections::{HashMap, HashSet};

use alloy::{
    consensus::{
        EthereumTxEnvelope, Receipt as AlloyReceipt, Signed, Transaction as TransactionTrait,
        TxEip1559, TxEip2930, TxEip4844, TxEip7702, TxLegacy, TxReceipt, TypedTransaction,
        transaction::{Recovered, TxType},
    },
    primitives::{Address, B256, Bloom, Bytes, Signature, U256},
    rpc::types::{
        Block as AlloyBlock, BlockTransactions, Header, eth::Transaction as AlloyTransaction,
    },
};
use charybdis::{macros::charybdis_model, types::Blob};
use reth_primitives_traits::transaction::TransactionInfo;
use revm::primitives::Log;
use serde::{Deserialize, Serialize};

use crate::wrapper::{AddressWrapper, B256Wrapper, BloomWrapper};

/// Block header information
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[charybdis_model(
    table_name = blocks,
    partition_keys = [number],
    clustering_keys = [],
)]
pub struct Block {
    pub hash: B256Wrapper,
    pub parent_hash: B256Wrapper,
    pub ommers_hash: B256Wrapper,
    pub beneficiary: AddressWrapper,
    pub state_root: B256Wrapper,
    pub transactions_root: B256Wrapper,
    pub receipts_root: B256Wrapper,
    pub number: i64,
    pub gas_used: i64,
    pub gas_limit: i64,
    pub extra_data: Blob,
    pub logs_bloom: BloomWrapper,
    pub timestamp: i64,
    pub difficulty: B256Wrapper,
    pub total_difficulty: Option<B256Wrapper>,
    pub base_fee_per_gas: Option<i64>,
    pub withdrawals_root: Option<B256Wrapper>,
    pub blob_gas_used: Option<i64>,
    pub excess_blob_gas: Option<i64>,
    pub parent_beacon_block_root: Option<B256Wrapper>,
    pub requests_hash: Option<B256Wrapper>,
    // pub uncles: Vec<B256Wrapper>,
}

/// Transaction information
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[charybdis_model(
    table_name = transactions,
    partition_keys = [block_number],
    clustering_keys = [transaction_index],
)]
pub struct Transaction {
    pub hash: B256Wrapper,
    pub nonce: i64,
    pub block_hash: Option<B256Wrapper>,
    pub block_number: Option<i64>,
    pub transaction_index: Option<i64>,
    pub from_address: AddressWrapper,
    pub to_address: Option<AddressWrapper>,
    pub value: B256Wrapper,
    pub gas_price: Option<i64>,  // TODO: support `Numeric` and `Jsonb` types
    pub max_fee_per_gas: i64,
    pub max_priority_fee_per_gas: Option<i64>,
    pub gas: i64,
    pub input: Blob,
    pub signature_y_parity: bool,
    pub signature_r: B256Wrapper,
    pub signature_s: B256Wrapper,
    pub chain_id: Option<i64>,
    // pub access_list: Option<AccessList>,
    pub transaction_type: i16,
    pub max_fee_per_blob_gas: Option<i64>,
    pub blob_versioned_hashes: Option<Vec<B256Wrapper>>,
}

impl From<Transaction> for TypedTransaction {
    fn from(value: Transaction) -> Self {
        match TxType::try_from(value.transaction_type as u64).unwrap() {
            TxType::Legacy => TxLegacy {
                chain_id: value.chain_id.map(|x| x as u64),
                nonce: value.nonce as u64,
                to: value.to_address.map(|x| Address::from(*x)).into(),
                value: value.value.to_u256(),
                input: value.input.into(),
                gas_limit: value.gas as u64,
                gas_price: value.gas_price.map(|x| x as u128).unwrap_or_default(),
                ..Default::default()
            }
            .into(), 
            TxType::Eip1559 => TxEip1559 {
                chain_id: value.chain_id.unwrap() as u64,
                nonce: value.nonce as u64,
                to: value.to_address.map(|x| Address::from(*x)).into(),
                value: value.value.to_u256(),
                input: value.input.into(),
                gas_limit: value.gas as u64,
                max_fee_per_gas: value.max_fee_per_gas as u128,
                max_priority_fee_per_gas: value.max_priority_fee_per_gas.map(|x| x as u128).unwrap_or_default(),
                ..Default::default()
            }
            .into(), // todo: access_list
            TxType::Eip2930 => TxEip2930 {
                chain_id: value.chain_id.unwrap() as u64,
                nonce: value.nonce as u64,
                to: value.to_address.map(|x| Address::from(*x)).into(),
                value: value.value.to_u256(),
                input: value.input.into(),
                gas_limit: value.gas as u64,
                gas_price: value.gas_price.map(|x| x as u128).unwrap_or_default(),
                ..Default::default()
            }
            .into(), // TODO: access_list
            TxType::Eip4844 => TxEip4844 {
                chain_id: value.chain_id.unwrap() as u64,
                nonce: value.nonce as u64,
                to: (*value.to_address.unwrap()).into(),
                value: value.value.to_u256(),
                input: value.input.into(),
                gas_limit: value.gas as u64,
                max_fee_per_gas: value.max_fee_per_gas as u128,
                max_priority_fee_per_gas: value.max_priority_fee_per_gas.map(|x| x as u128).unwrap_or_default(),
                ..Default::default()
            }
            .into(), // todo
            TxType::Eip7702 => TxEip7702 {
                chain_id: value.chain_id.unwrap() as u64,
                nonce: value.nonce as u64,
                to: (*value.to_address.unwrap()).into(),
                value: value.value.to_u256(),
                input: value.input.into(),
                gas_limit: value.gas as u64,
                max_fee_per_gas: value.max_fee_per_gas as u128,
                max_priority_fee_per_gas: value.max_priority_fee_per_gas.map(|x| x as u128).unwrap_or_default(),
                ..Default::default()
            }
            .into(), // TODO
        }
    }
}

impl From<Transaction> for AlloyTransaction {
    fn from(value: Transaction) -> Self {
        let tx_info = TransactionInfo {
            hash: Some(*value.hash),
            index: value.transaction_index.map(|x| x as u64),
            block_hash: value.block_hash.clone().map(|x| *x),
            block_number: value.block_number.map(|x| x as u64),
            ..Default::default()
        }; // TODO: base_fee
        let signature = Signature::new(
            value.signature_r.clone().to_u256(),
            value.signature_s.clone().to_u256(),
            value.signature_y_parity,
        );
        let from = (*value.from_address).clone().into();
        let tx: TypedTransaction = value.into();

        let signed = Signed::new_unchecked(tx, signature, tx_info.hash.unwrap());
        let recovered = Recovered::new_unchecked(EthereumTxEnvelope::from(signed), from);

        Self::from_transaction(recovered, tx_info)
    }
}

pub fn from_alloy_block(block: AlloyBlock) -> (Block, Vec<Transaction>) {
    let header = Block {
        hash: block.header.hash.into(),
        parent_hash: block.header.parent_hash.into(),
        ommers_hash: block.header.ommers_hash.into(),
        beneficiary: block.header.beneficiary.0.into(),
        state_root: block.header.state_root.into(),
        transactions_root: block.header.transactions_root.into(),
        receipts_root: block.header.receipts_root.into(),
        number: block.header.number as i64,
        gas_used: block.header.gas_used as i64,
        gas_limit: block.header.gas_limit as i64,
        extra_data: block.header.extra_data.to_vec(),
        logs_bloom: block.header.logs_bloom.0.into(),
        timestamp: block.header.timestamp as i64,
        difficulty: B256::from(block.header.difficulty).into(),
        total_difficulty: block.header.total_difficulty.map(|x| B256::from(x).into()),
        base_fee_per_gas: block.header.base_fee_per_gas.map(|x| x as i64),
        withdrawals_root: block.header.withdrawals_root.map(Into::into),
        blob_gas_used: block.header.blob_gas_used.map(|x| x as i64),
        excess_blob_gas: block.header.excess_blob_gas.map(|x| x as i64),
        parent_beacon_block_root: block.header.parent_beacon_block_root.map(Into::into),
        requests_hash: block.header.requests_hash.map(Into::into),
        // uncles: block.uncles.into_iter().map(Into::into).collect(),
    };

    if !block.transactions.is_full() {
        panic!("Only full transaction supported.");
    }

    let transactions = block
        .transactions
        .txns()
        .map(|tx| Transaction {
            hash: (*tx.inner.hash()).into(),
            nonce: tx.nonce() as i64,
            block_hash: tx.block_hash.map(Into::into),
            block_number: tx.block_number.map(|n| n as i64),
            transaction_index: tx.transaction_index.map(|n| n as i64),
            from_address: (*tx.inner.signer()).into(),
            to_address: tx.to().map(|x| (*x).into()),
            value: B256::from(tx.value()).into(),
            gas_price: tx.gas_price().and_then(|v| i64::try_from(v).ok()),
            max_fee_per_gas: tx.max_fee_per_gas() as i64,
            max_priority_fee_per_gas: tx.max_priority_fee_per_gas().and_then(|v| i64::try_from(v).ok()),
            gas: tx.gas_limit() as i64,
            input: tx.input().to_vec(),
            signature_y_parity: tx.inner.signature().v(),
            signature_r: B256::from(tx.inner.signature().r()).into(),
            signature_s: B256::from(tx.inner.signature().s()).into(),
            chain_id: tx.chain_id().map(|n| n as i64),
            transaction_type: tx.inner.tx_type() as i16,
            max_fee_per_blob_gas: tx.max_fee_per_blob_gas().and_then(|v| i64::try_from(v).ok()),
            blob_versioned_hashes: tx
                .blob_versioned_hashes()
                .map(|hashes| hashes.iter().map(|hash| (*hash).into()).collect()),
        })
        .collect();

    (header, transactions)
}

impl Block {
    pub fn into_alloy_block(self, txs: Vec<Transaction>, full: bool) -> AlloyBlock {
        let header_inner = alloy::consensus::Header {
            parent_hash: *self.parent_hash,
            ommers_hash: *self.ommers_hash,
            beneficiary: (*self.beneficiary).into(),
            state_root: *self.state_root,
            transactions_root: *self.transactions_root,
            receipts_root: *self.receipts_root,
            number: self.number as u64,
            gas_used: self.gas_used as u64,
            gas_limit: self.gas_limit as u64,
            extra_data: self.extra_data.into(),
            logs_bloom: (*self.logs_bloom).into(),
            timestamp: self.timestamp as u64,
            difficulty: self.difficulty.to_u256(),
            base_fee_per_gas: self.base_fee_per_gas.map(|x| x as u64),
            withdrawals_root: self.withdrawals_root.map(|x| *x),
            blob_gas_used: self.blob_gas_used.map(|x| x as u64),
            excess_blob_gas: self.excess_blob_gas.map(|x| x as u64),
            parent_beacon_block_root: self.parent_beacon_block_root.map(|x| *x),
            requests_hash: self.requests_hash.map(|x| *x),
            mix_hash: Default::default(), // TODO
            nonce: Default::default(),    // TODO
        };
        let header = Header {
            hash: *self.hash,
            inner: header_inner,
            total_difficulty: self.total_difficulty.map(|x| x.to_u256()),
            size: None, // TODO
        };

        let transactions = if full {
            BlockTransactions::Full(txs.into_iter().map(Into::into).collect())
        } else {
            BlockTransactions::Hashes(txs.into_iter().map(|tx| (*tx.hash).into()).collect())
        };

        AlloyBlock {
            header,
            transactions,
            uncles: vec![],
            withdrawals: None,
        }
    }
}

/// Transaction receipt
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionReceipt {
    pub transaction_hash: B256,
    pub transaction_index: Option<u64>,
    pub block_hash: Option<B256>,
    pub block_number: Option<u64>,
    pub from: Address,
    pub to: Option<Address>,
    pub cumulative_gas_used: u64,
    pub gas_used: u64,
    pub contract_address: Option<Address>,
    pub logs: Vec<Log>,
    pub logs_bloom: Bloom,
    pub status: bool,
    pub effective_gas_price: u128,
}

pub fn from_alloy_receipt(receipt: AlloyReceipt) -> TransactionReceipt {
    TransactionReceipt {
        transaction_hash: todo!(),
        transaction_index: todo!(),
        block_hash: todo!(),
        block_number: todo!(),
        from: todo!(),
        to: todo!(),
        cumulative_gas_used: receipt.cumulative_gas_used,
        gas_used: todo!(),
        contract_address: todo!(),
        logs: receipt.logs,
        logs_bloom: todo!(),
        status: receipt.status(),
        effective_gas_price: todo!(),
    }
}

/// Blockchain state changes from transaction execution
#[derive(Debug, Clone, Default)]
pub struct StateChanges {
    pub balance_changes: HashMap<Address, U256>,
    pub nonce_changes: HashMap<Address, u64>,
    pub storage_changes: HashMap<Address, HashMap<B256, B256>>,
    pub code_changes: HashMap<Address, Bytes>,
    pub accounts_del: HashSet<Address>,
    pub logs: Vec<Log>,
}

/// Block header information
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[charybdis_model(
    table_name = sync_status,
    partition_keys = [id],
    clustering_keys = [],
)]
pub struct SyncStatus {
    pub id: String,
    pub value: i64, // TODO: should i convert it to string? this may become handy in the future
}