use std::fmt;
use std::io;
use std::num::ParseIntError;
use thiserror::Error;

// === Part 1: Manual custom error (learning) ===
#[derive(Debug)]
enum ManualVaultError {
    Io(io::Error),
    ParseInt(ParseIntError),
    InvalidKey(String),
}

impl fmt::Display for ManualVaultError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ManualVaultError::Io(e) => write!(f, "IO: {}", e),
            ManualVaultError::ParseInt(e) => write!(f, "parse: {}", e),
            ManualVaultError::InvalidKey(k) => write!(f, "invalid key: {}", k),
        }
    }
}

impl std::error::Error for ManualVaultError {}

impl From<io::Error> for ManualVaultError {
    fn from(e: io::Error) -> Self {
        ManualVaultError::Io(e)
    }
}

impl From<ParseIntError> for ManualVaultError {
    fn from(e: ParseIntError) -> Self {
        ManualVaultError::ParseInt(e)
    }
}

fn manual_load_port(s: &str) -> Result<u16, ManualVaultError> {
    let port: u16 = s.trim().parse()?;
    if port == 0 {
        return Err(ManualVaultError::InvalidKey(String::from("port must be > 0")));
    }
    Ok(port)
}

// === Part 2: thiserror version ===
#[derive(Debug, Error)]
enum VaultError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    #[error("parse error: {0}")]
    ParseInt(#[from] ParseIntError),

    #[error("invalid key: {0}")]
    InvalidKey(String),

    #[error("key not found: {0}")]
    NotFound(String),
}

fn load_port(s: &str) -> Result<u16, VaultError> {
    let port: u16 = s.trim().parse()?;
    if port == 0 {
        return Err(VaultError::InvalidKey(String::from("port must be > 0")));
    }
    Ok(port)
}

// === Part 3: anyhow ===
use anyhow::{Context, Result as AnyResult};

fn anyhow_load(s: &str) -> AnyResult<u16> {
    let port: u16 = s.trim().parse()
        .context("failed to parse port")?;
    if port == 0 {
        anyhow::bail!("port must be > 0");  // early return error
    }
    Ok(port)
}

fn main() {
    // === Manual error ===
    println!("--- Manual error ---");
    for s in ["8080", "0", "abc"] {
        match manual_load_port(s) {
            Ok(p) => println!("ok: port {}", p),
            Err(e) => println!("err: {} (debug: {:?})", e, e),
        }
    }

    // === thiserror ===
    println!("\n--- thiserror ---");
    for s in ["8080", "0", "abc"] {
        match load_port(s) {
            Ok(p) => println!("ok: port {}", p),
            Err(e) => println!("err: {}", e),
        }
    }

    // === anyhow ===
    println!("\n--- anyhow ---");
    for s in ["8080", "0", "abc"] {
        match anyhow_load(s) {
            Ok(p) => println!("ok: port {}", p),
            Err(e) => println!("err: {:#}", e),  // {:#} prints full context chain
        }
    }

    // === Box<dyn Error> ===
    println!("\n--- Box<dyn Error> ---");
    match boxed_load("8080") {
        Ok(p) => println!("ok: {}", p),
        Err(e) => println!("err: {}", e),
    }
    match boxed_load("abc") {
        Ok(p) => println!("ok: {}", p),
        Err(e) => println!("err: {}", e),
    }
}

use std::error::Error;

fn boxed_load(s: &str) -> Result<u16, Box<dyn Error>> {
    let port: u16 = s.trim().parse()?;
    Ok(port)
}
