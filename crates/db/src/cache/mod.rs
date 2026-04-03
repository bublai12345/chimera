use std::env;

use alloy::primitives::B256;
use anyhow::Result;
use serde::{Serialize, de::DeserializeOwned};

pub(self) mod cache_key;
mod in_memory;
mod redis;

use crate::model::{Block, Transaction};
use cache_key::{CacheKey, keys};
use in_memory::QuickCache;
use redis::RedisCache;

#[derive(Clone)]
pub struct CacheManager {
    l1: QuickCache,
    l2: RedisCache,
}

impl CacheManager {
    pub fn init() -> Self {
        let enable_quick_cache = env::var("ENABLE_QUICK_CACHE")
            .unwrap_or("true".to_string())
            .parse()
            .expect("ENABLE_QUICK_CACHE must be a boolean");
        let l1 = QuickCache::init(enable_quick_cache);

        let enable_redis = env::var("ENABLE_REDIS_CACHE")
            .unwrap_or("true".to_string())
            .parse()
            .expect("ENABLE_REDIS_CACHE must be a boolean");
        let l2 = RedisCache::init(enable_redis);

        Self { l1, l2 }
    }
}

pub trait Cache {
    fn init(enable: bool) -> Self;
    async fn set<T: Serialize>(&self, key: &CacheKey<T>, value: &T) -> Result<()>;
    async fn get<T: DeserializeOwned>(&self, key: &CacheKey<T>) -> Result<Option<T>>;
}

macro_rules! get_from_cache {
    ($self:ident, $key:tt) => {{
        // First, check the L1 cache (in-memory)
        if let Some(value) = $self.l1.get(&$key).await? {
            return Ok(Some(value));
        }

        // Then, check the L2 cache (Redis) and move the value up to L1 if found
        if let Some(value) = $self.l2.get(&$key).await? {
            $self.l1.set(&$key, &value).await?;
            return Ok(Some(value));
        }

        Ok(None)
    }};
}

// TODO: remove `Result`s, cache errors should only be logged without breaking the execution flaw
impl CacheManager {
    pub async fn cache_tx(&self, tx: &Transaction) -> Result<()> {
        let key = keys::tx(&tx.hash);
        self.l1.set(&key, tx).await?;
        self.l2.set(&key, tx).await
    }

    pub async fn get_tx(&self, tx_hash: &B256) -> Result<Option<Transaction>> {
        let key = keys::tx(tx_hash);
        get_from_cache!(self, key)
    }

    pub async fn cache_block_by_num(&self, block: &(Block, Vec<Transaction>)) -> Result<()> {
        let key = keys::block_by_num(block.0.number);
        self.l1.set(&key, block).await?;
        self.l2.set(&key, block).await
    }

    pub async fn get_block_by_num(
        &self,
        block_number: i64,
    ) -> Result<Option<(Block, Vec<Transaction>)>> {
        let key = keys::block_by_num(block_number);
        get_from_cache!(self, key)
    }
}
