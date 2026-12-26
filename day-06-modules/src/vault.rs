pub mod entry;
pub mod error;

// Re-export — simple public API
pub use entry::VaultEntry;
pub use error::VaultError;

use std::collections::HashMap;

pub struct Vault {
    entries: HashMap<String, String>,
}

impl Vault {
    pub fn new() -> Self {
        Vault {
            entries: HashMap::new(),
        }
    }

    pub fn put(&mut self, key: &str, value: &str) -> Result<(), VaultError> {
        if key.is_empty() {
            return Err(VaultError::InvalidKey(String::from("empty key")));
        }
        self.entries.insert(key.to_string(), value.to_string());
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<&String, VaultError> {
        self.entries
            .get(key)
            .ok_or_else(|| VaultError::NotFound(key.to_string()))
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }
}
