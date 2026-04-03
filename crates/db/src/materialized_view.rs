use charybdis::{macros::charybdis_view_model, types::Blob};

use crate::{
    model::Transaction,
    wrapper::{AddressWrapper, B256Wrapper},
};

#[derive(Debug, Clone, Default)]
#[charybdis_view_model(
    table_name=transactions_by_hash,
    base_table=transactions,
    partition_keys=[hash],
    clustering_keys=[block_number, transaction_index]
)]
pub struct TransactionByHash {
    // TODO: is there a way to avoid copy-pasting the fields?
    pub hash: B256Wrapper,
    pub nonce: i64,
    pub block_hash: Option<B256Wrapper>,
    pub block_number: Option<i64>,
    pub transaction_index: Option<i64>,
    pub from_address: AddressWrapper,
    pub to_address: Option<AddressWrapper>,
    pub value: B256Wrapper,
    pub gas: i64,
    pub input: Blob,
    pub signature_y_parity: bool,
    pub signature_r: B256Wrapper,
    pub signature_s: B256Wrapper,
    pub chain_id: Option<i64>,
    pub transaction_type: i16,
    pub blob_versioned_hashes: Option<Vec<B256Wrapper>>,
    pub gas_price: Option<i64>, // TODO: support `Numeric` and `Jsonb` types
    pub max_fee_per_gas: i64,
    pub max_priority_fee_per_gas: Option<i64>,
    pub max_fee_per_blob_gas: Option<i64>,
}

impl From<TransactionByHash> for Transaction {
    fn from(value: TransactionByHash) -> Self {
        Transaction {
            hash: value.hash,
            nonce: value.nonce,
            block_hash: value.block_hash,
            block_number: value.block_number,
            transaction_index: value.transaction_index,
            from_address: value.from_address,
            to_address: value.to_address,
            value: value.value,
            gas: value.gas,
            input: value.input,
            signature_y_parity: value.signature_y_parity,
            signature_r: value.signature_r,
            signature_s: value.signature_s,
            chain_id: value.chain_id,
            transaction_type: value.transaction_type,
            blob_versioned_hashes: value.blob_versioned_hashes,
            gas_price: value.gas_price,
            max_fee_per_gas: value.max_fee_per_gas,
            max_priority_fee_per_gas: value.max_priority_fee_per_gas,
            max_fee_per_blob_gas: value.max_fee_per_blob_gas,
        }
    }
}