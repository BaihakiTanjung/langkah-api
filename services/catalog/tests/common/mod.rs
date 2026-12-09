use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use catalog::cache::Cache;

/// Cache palsu untuk test decorator. Meniru semantik Redis yang penting:
/// GET/SET/SCAN-prefix, dan mencatat setiap operasi agar bisa di-assert.
#[derive(Default)]
pub struct FakeCache {
    pub data: Mutex<HashMap<String, String>>,
    pub gets: Mutex<Vec<String>>,
    pub sets: Mutex<Vec<String>>,
    pub deletes: Mutex<Vec<String>>,
    pub prefix_deletes: Mutex<Vec<String>>,
}

impl FakeCache {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn keys(&self) -> Vec<String> {
        let mut k: Vec<String> = self.data.lock().unwrap().keys().cloned().collect();
        k.sort();
        k
    }

    pub fn seed(&self, key: &str, value: &str) {
        self.data
            .lock()
            .unwrap()
            .insert(key.to_string(), value.to_string());
    }

    pub fn get_count(&self) -> usize {
        self.gets.lock().unwrap().len()
    }

    pub fn was_prefix_deleted(&self, prefix: &str) -> bool {
        self.prefix_deletes
            .lock()
            .unwrap()
            .iter()
            .any(|p| p == prefix)
    }
}

#[async_trait]
impl Cache for FakeCache {
    async fn get(&self, key: &str) -> Option<String> {
        self.gets.lock().unwrap().push(key.to_string());
        self.data.lock().unwrap().get(key).cloned()
    }

    async fn set(&self, key: &str, value: String, _ttl: Duration) {
        self.sets.lock().unwrap().push(key.to_string());
        self.data.lock().unwrap().insert(key.to_string(), value);
    }

    async fn delete_prefix(&self, prefix: &str) {
        self.prefix_deletes.lock().unwrap().push(prefix.to_string());
        self.data
            .lock()
            .unwrap()
            .retain(|k, _| !k.starts_with(prefix));
    }

    async fn delete(&self, key: &str) {
        self.deletes.lock().unwrap().push(key.to_string());
        self.data.lock().unwrap().remove(key);
    }
}
