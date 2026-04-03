use std::marker::PhantomData;

use alloy::primitives::B256;

use crate::model::{Block, Transaction};

pub struct CacheKey<T> {
    pub key: String,
    data: PhantomData<T>, // indicates the expected value type
}

impl<T> From<String> for CacheKey<T> {
    fn from(key: String) -> Self {
        CacheKey {
            key,
            data: PhantomData,
        }
    }
}

pub mod keys {
    use super::*;

    pub fn tx(tx_hash: &B256) -> CacheKey<Transaction> {
        format!("DATA_TX_{:?}", tx_hash).into()
    }

    pub fn block_by_num(block_number: i64) -> CacheKey<(Block, Vec<Transaction>)> {
        format!("DATA_BLOCK_NUM_{:?}", block_number).into()
    }
}
