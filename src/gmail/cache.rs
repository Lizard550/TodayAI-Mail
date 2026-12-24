use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde_json::Value;

pub struct Cache {
    entries: HashMap<String, (Instant, Value)>,
}

impl Cache {
    pub fn new() -> Cache {
        Cache {
            entries: HashMap::new(),
        }
    }

    pub fn get(&mut self, key: &str) -> Option<Value> {
        let (expires, value) = self.entries.get(key)?;
        if Instant::now() >= *expires {
            self.entries.remove(key);
            return None;
        }
        Some(value.clone())
    }

    pub fn put(&mut self, key: String, value: Value, ttl_seconds: u64) {
        if ttl_seconds == 0 {
            return;
        }
        self.entries.insert(
            key,
            (Instant::now() + Duration::from_secs(ttl_seconds), value),
        );
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
