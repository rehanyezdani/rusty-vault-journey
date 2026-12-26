mod vault;

use vault::{Vault, VaultEntry, VaultError};

fn main() {
    //Re-exportes types directly use
    let entry = VaultEntry::new("db_password", "hunter2");
    println!("Entry: {}", entry.summary());

    //Vault use
    let mut v = Vault::new();

    match v.put("db_password", "hunter2") {
        Ok(()) => println!("Inserted"),
        Err(e) => println!("Error: {}", e),

    }

    match v.put("", "empty-key-test") {
        Ok(()) => println!("Inserted (should not happen)"),
        Err(VaultError::InvalidKey(msg)) => println!("Expected error: {}", msg),
        Err(e) => println!("Other error: {}", e),
    }

    match v.get("db_password") {
        Ok(value) => println!("Got: {}", value),
        Err(VaultError::NotFound(key)) => println!("Not found: {}", key),
        Err(e) => println!("Other error: {}", e),
    }

    println!("Total entries: {}", v.count());

}
