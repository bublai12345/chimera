use std::env;

use anyhow::Result;
use deadpool_redis::{
    Config, Pool, Runtime,
    redis::{AsyncCommands, SetExpiry, SetOptions},
};
use serde::{Serialize, de::DeserializeOwned};

use super::{Cache, cache_key::CacheKey};

#[derive(Clone, Default)]
pub struct RedisCache {
    pool: Option<Pool>,
    expiry: u64,
}

impl RedisCache {
    fn options(&self) -> SetOptions {
        SetOptions::default().with_expiration(SetExpiry::EX(self.expiry))
    }
}

impl Cache for RedisCache {
    fn init(enable: bool) -> Self {
        let pool = if enable {
            let redis_url = "redis://redis:6379".to_string();
            let mut cfg = Config::from_url(redis_url);
            cfg.pool = Some(deadpool_redis::PoolConfig::new(64));
            Some(cfg.create_pool(Some(Runtime::Tokio1)).unwrap())
        } else {
            None
        };

        let expiry = env::var("REDIS_CACHE_EXPIRY")
            .unwrap_or("600".to_string())
            .parse()
            .expect("REDIS_CACHE_EXPIRY must be a number");

        Self { pool, expiry }
    }

    async fn set<T: Serialize>(&self, key: &CacheKey<T>, value: &T) -> Result<()> {
        if let Some(pool) = &self.pool {
            let mut con = pool.get().await?;
            () = con
                .set_options(key.key.clone(), postcard::to_stdvec(value)?, self.options())
                .await?;
        }
        Ok(())
    }

    async fn get<T: DeserializeOwned>(&self, key: &CacheKey<T>) -> Result<Option<T>> {
        match &self.pool {
            None => Ok(None),
            Some(pool) => {
                let mut con = pool.get().await?;
                let value: Option<Vec<u8>> = con.get(key.key.clone()).await?;
                match value {
                    Some(value) => Ok(Some(postcard::from_bytes(&value)?)),
                    None => Ok(None),
                }
            }
        }
    }
}
