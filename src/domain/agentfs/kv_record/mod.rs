pub mod types;

use crate::error::Result;
pub use types::KvKey;
use serde::{Serialize, de::DeserializeOwned};

pub struct Empty;
pub struct Populated<T> {
    pub value: T,
    pub updated_at: u64,
}

pub struct KvRecord<S> {
    pub key: KvKey,
    pub state: S,
}

impl KvRecord<Empty> {
    pub fn new(key: KvKey) -> Self {
        Self { key, state: Empty }
    }

    pub fn set<T: Serialize + DeserializeOwned>(self, value: T, timestamp: u64) -> KvRecord<Populated<T>> {
        KvRecord {
            key: self.key,
            state: Populated { value, updated_at: timestamp },
        }
    }
}

impl<T: Serialize + DeserializeOwned> KvRecord<Populated<T>> {
    pub fn update(mut self, value: T, timestamp: u64) -> Self {
        self.state.value = value;
        self.state.updated_at = timestamp;
        self
    }

    pub fn delete(self) -> KvRecord<Empty> {
        KvRecord { key: self.key, state: Empty }
    }
}

#[cfg(test)]
mod tests;
