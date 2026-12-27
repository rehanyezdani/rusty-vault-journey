use std::collections::HashMap;
use std::fmt;

// === TRAIT DEFINITION ===
trait Storage {
    fn save(&mut self, key: &str, value: &str) -> Result<(), String>;
    fn load(&self, key: &str) -> Result<Option<String>, String>;
    fn delete(&mut self, key: &str) -> Result<(), String>;

    // Default method — implement karna optional
    fn exists(&self, key: &str) -> bool {
        matches!(self.load(key), Ok(Some(_)))
    }
}

// === IMPLEMENTATION 1: InMemoryStorage ===
struct InMemoryStorage {
    data: HashMap<String, String>,
}

impl InMemoryStorage {
    fn new() -> Self {
        InMemoryStorage { data: HashMap::new() }
    }
}

impl Storage for InMemoryStorage {
    fn save(&mut self, key: &str, value: &str) -> Result<(), String> {
        if key.is_empty() {
            return Err(String::from("key empty"));
        }
        self.data.insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn load(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.data.get(key).cloned())
    }

    fn delete(&mut self, key: &str) -> Result<(), String> {
        self.data.remove(key);
        Ok(())
    }

    // Override default — faster
    fn exists(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }
}

// === IMPLEMENTATION 2: CountStorage (demo — total saves counts) ===
struct CountStorage {
    inner: InMemoryStorage,
    saves: usize,
}

impl CountStorage {
    fn new() -> Self {
        CountStorage {
            inner: InMemoryStorage::new(),
            saves: 0,
        }
    }
}

impl Storage for CountStorage {
    fn save(&mut self, key: &str, value: &str) -> Result<(), String> {
        self.saves += 1;
        self.inner.save(key, value)
    }

    fn load(&self, key: &str) -> Result<Option<String>, String> {
        self.inner.load(key)
    }

    fn delete(&mut self, key: &str) -> Result<(), String> {
        self.inner.delete(key)
    }
}

// === GENERIC FUNCTION with trait bound ===
fn save_and_load<S: Storage>(storage: &mut S, key: &str, value: &str) {
    match storage.save(key, value) {
        Ok(()) => println!("  saved '{}'", key),
        Err(e) => println!("  save failed: {}", e),
    }

    match storage.load(key) {
        Ok(Some(v)) => println!("  loaded '{}' = '{}'", key, v),
        Ok(None) => println!("  '{}' not found", key),
        Err(e) => println!("  load failed: {}", e),
    }
}

// === TRAIT OBJECT (dyn) — polymorphic ===
fn storage_demo(storage: &mut dyn Storage) {
    println!("  [via trait object]");
    let _ = storage.save("dyn_key", "dyn_value");
    if let Ok(Some(v)) = storage.load("dyn_key") {
        println!("  loaded: {}", v);
    }
}

// === GENERICS WITH MULTIPLE BOUNDS ===
fn show_item<T: fmt::Display + Clone>(item: T) {
    let cloned = item.clone();
    println!("  Display: {}, cloned also Display: {}", item, cloned);
}

// === CUSTOM TYPE WITH DERIVES ===
#[derive(Debug, Clone, PartialEq)]
struct Secret {
    key: String,
    value: String,
}

impl Secret {
    fn new(key: &str, value: &str) -> Self {
        Secret {
            key: key.to_string(),
            value: value.to_string(),
        }
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Secret({} = ***)", self.key)   // value hide
    }
}

// === GENERIC STRUCT ===
struct Vault<S: Storage> {
    storage: S,
}

impl<S: Storage> Vault<S> {
    fn new(storage: S) -> Self {
        Vault { storage }
    }

    fn put(&mut self, key: &str, value: &str) -> Result<(), String> {
        self.storage.save(key, value)
    }

    fn get(&self, key: &str) -> Result<Option<String>, String> {
        self.storage.load(key)
    }
}

fn main() {
    // === InMemoryStorage with trait methods ===
    println!("=== InMemoryStorage ===");
    let mut storage = InMemoryStorage::new();
    save_and_load(&mut storage, "db_password", "hunter2");
    println!("  exists db_password: {}", storage.exists("db_password"));
    println!("  exists missing: {}", storage.exists("missing"));
    let _ = storage.delete("db_password");
    println!("  exists after delete: {}", storage.exists("db_password"));

    // === CountStorage ===
    println!("\n=== CountStorage ===");
    let mut cs = CountStorage::new();
    save_and_load(&mut cs, "k1", "v1");
    save_and_load(&mut cs, "k2", "v2");
    println!("  total saves: {}", cs.saves);

    // === Trait object (dyn) ===
    println!("\n=== Trait object ===");
    let mut s: Box<dyn Storage> = Box::new(InMemoryStorage::new());
    storage_demo(s.as_mut());

    // === Generic function ===
    println!("\n=== Generic function ===");
    show_item("hello");
    show_item(42);
    show_item(Secret::new("api_key", "secret"));

    // === Custom type derives ===
    println!("\n=== Derives ===");
    let s1 = Secret::new("api_key", "secret123");
    let s2 = s1.clone();
    println!("  Debug: {:?}", s1);
    println!("  Display: {}", s1);
    println!("  PartialEq: {}", s1 == s2);

    // === Generic struct ===
    println!("\n=== Generic Vault ===");
    let mut vault = Vault::new(InMemoryStorage::new());
    vault.put("key1", "value1").unwrap();
    println!("  get key1: {:?}", vault.get("key1"));
    println!("  get missing: {:?}", vault.get("missing"));
}
