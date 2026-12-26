use std::fmt;

#[derive(Debug)]
pub enum VaultError {
    NotFound(String),
    InvalidKey(String),
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            VaultError::NotFound(k) => write!(f, "key not found: {}", k),
            VaultError::InvalidKey(k) => write!(f, "invalid key: {}", k),
        }
    }
}

impl std::error::Error for VaultError {}

