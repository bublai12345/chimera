use std::{env, sync::Arc};

use anyhow::Result;
use quick_cache::{Weighter, sync::Cache as QuickCacheSync};
use serde::{Serialize, de::DeserializeOwned};

use super::{Cache, cache_key::CacheKey};

#[derive(Clone)]
struct VecWeighter;

// The cache value type. There are some performance-related comments:
// 1. the `Arc` is required to avoid data cloning, see https://docs.rs/quick_cache/latest/quick_cache/sync/struct.Cache.html#value
// 2. the `Vec<u8>` & postcard logic was simply copied from `redis.rs`, original structs can be used instead;
//    however, it doesn't make sense to create a `enum` holding all possible value types, as its size will exceed the largest element's one;
//    so, there should be distinct caches to hold different value types - and `Arc` should either disappear
//    or be porpagated outside the module, which is undesirable.
type Value = Arc<Vec<u8>>;

impl Weighter<String, Value> for VecWeighter {
    fn weight(&self, _key: &String, val: &Value) -> u64 {
        if val.is_empty() {
            unreachable!("Trying to cache an empty value")
        }
        val.len() as u64
    }
}

#[derive(Clone)]
pub struct QuickCache {
    inner: Option<Arc<QuickCacheSync<String, Value, VecWeighter>>>,
}

impl Cache for QuickCache {
    fn init(enable: bool) -> Self {
        if enable {
            let item_capacity = env::var("QUICK_CACHE_ITEMS_CAPACITY")
                .unwrap_or("100".to_string()) // TODO
                .parse()
                .expect("QUICK_CACHE_ITEMS_CAPACITY must be a number");
            let weight_capacity = env::var("QUICK_CACHE_WEIGHT_CAPACITY")
                .unwrap_or("100000".to_string()) // TODO
                .parse()
                .expect("QUICK_CACHE_WEIGHT_CAPACITY must be a number");
            let inner = QuickCacheSync::with_weighter(item_capacity, weight_capacity, VecWeighter);
            Self {
                inner: Some(Arc::new(inner)),
            }
        } else {
            Self { inner: None }
        }
    }

    async fn set<T: Serialize>(&self, key: &CacheKey<T>, value: &T) -> Result<()> {
        if let Some(inner) = &self.inner {
            inner.insert(key.key.clone(), Arc::new(postcard::to_stdvec(&value)?));
        }
        Ok(())
    }

    async fn get<T: DeserializeOwned>(&self, key: &CacheKey<T>) -> Result<Option<T>> {
        match &self.inner {
            None => Ok(None),
            Some(inner) => match inner.get(&key.key) {
                None => Ok(None),
                Some(value) => Ok(Some(postcard::from_bytes(&value)?)),
            },
        }
    }
}
