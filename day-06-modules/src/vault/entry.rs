#[derive(Debug, Clone)]
pub struct VaultEntry {
    pub key: String,
    pub value: String,
}

impl VaultEntry {
    pub fn new(key: &str, value: &str) -> Self {
        VaultEntry {
            key: key.to_string(),
            value: value.to_string(),
        }
    }

    pub fn summary(&self) -> String {
        format!("{} = {}", self.key, self.value)
    }
}
