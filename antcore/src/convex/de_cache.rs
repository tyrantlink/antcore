use std::{
    any::Any,
    collections::HashMap,
    hash::{Hash, Hasher},
    ops::Deref,
    sync::{Arc, OnceLock},
    time::{Duration, Instant}
};

use anyhow::Result;
use convex::Value;
use dashmap::DashMap;
use futures::StreamExt;
use rustc_hash::FxHasher;
use serde::Deserialize;
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
    unbounded_channel
};
use tokio_util::time::DelayQueue;

use crate::{convex::from_value, log};


static DE_CACHE: OnceLock<DECache> = OnceLock::new();

const CACHE_EXPIRY_DURATION: Duration = Duration::from_mins(10);


pub struct DECache {
    cache:     Arc<DashMap<Arc<str>, DECacheEntry>>,
    expiry_tx: UnboundedSender<Arc<str>>
}

#[derive(Clone)]
pub struct DECacheEntry {
    pub created_at:   Instant,
    pub deserialized: Arc<dyn Any + Send + Sync>,
    pub value_hash:   u64
}

impl DECache {
    pub fn read<T: Send + Sync + 'static + for<'de> Deserialize<'de>>(
        &self,
        cache_key: &str,
        value: &Value
    ) -> Option<Arc<T>> {
        let entry = self.cache.get(cache_key)?.clone();

        if entry.is_expired() {
            self.cache.remove(cache_key);
            return None;
        }

        if !entry.equals(value) {
            return None;
        }

        let Ok(cached) = entry.deserialized.clone().downcast::<T>() else {
            // TODO debug better i dunno
            log::error!("downcast failed");
            return None;
        };

        Some(cached)
    }

    pub fn write<T: Send + Sync + 'static + for<'de> Deserialize<'de>>(
        &self,
        cache_key: String,
        value: &Value
    ) -> Result<Arc<T>> {
        let response = Arc::new(from_value::<T>(value)?);
        let key = Arc::<str>::from(cache_key);

        self.cache
            .insert(key.clone(), DECacheEntry::new(value, response.clone()));
        self.expiry_tx.send(key)?;

        Ok(response)
    }
}

impl DECacheEntry {
    pub fn equals(&self, value: &Value) -> bool {
        self.value_hash == Self::hash_value(value)
    }

    fn hash_value(value: &Value) -> u64 {
        let mut hasher = FxHasher::default();
        format!("{value:?}").hash(&mut hasher);
        hasher.finish()
    }

    pub fn is_expired(&self) -> bool {
        Instant::now()
            .duration_since(self.created_at)
            .gt(&CACHE_EXPIRY_DURATION)
    }

    pub fn new<T>(value: &Value, deserialized: Arc<T>) -> Self
    where T: Send + Sync + 'static {
        Self {
            value_hash: Self::hash_value(value),
            deserialized,
            created_at: Instant::now()
        }
    }
}

impl Deref for DECache {
    type Target = DashMap<Arc<str>, DECacheEntry>;

    fn deref(&self) -> &Self::Target {
        &self.cache
    }
}

async fn cache_expiry_manager(mut rx: UnboundedReceiver<Arc<str>>) {
    let cache = de_cache();
    let mut delay_queue = DelayQueue::new();
    let mut key_map = HashMap::new();

    loop {
        tokio::select! {
            Some(key) = rx.recv() => {
                if let Some(existing_key) = key_map.get(&key) {
                    let _ = delay_queue.try_remove(existing_key);
                }

                key_map.insert(
                    key.clone(),
                    delay_queue.insert(key, CACHE_EXPIRY_DURATION)
                );
            }
            Some(expired) = delay_queue.next() => {
                let key = expired.into_inner();
                key_map.remove(&key);
                cache.remove(&key);
            }
        }
    }
}

#[must_use]
pub fn de_cache() -> &'static DECache {
    DE_CACHE.get_or_init(|| {
        let (tx, rx) = unbounded_channel();

        tokio::spawn(cache_expiry_manager(rx));

        DECache {
            cache:     Arc::new(DashMap::new()),
            expiry_tx: tx
        }
    })
}
