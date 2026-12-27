#[derive(Debug, Clone)]
struct VaultEntry {
    key: String,
    value: String,
}

impl VaultEntry {
    fn new(key: &str, value: &str) -> Self {
        VaultEntry {
            key: key.to_string(),
            value: value.to_string(),
        }
    }
}

struct Vault {
    entries: Vec<VaultEntry>,
}

impl Vault {
    fn new() -> Self {
        Vault { entries: Vec::new() }
    }

    fn put(&mut self, key: &str, value: &str) {
        self.entries.push(VaultEntry::new(key, value));
    }

    // --- ITERATOR METHODS ---

    // List all keys — collect se Vec<String>
    fn list_keys(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|e| e.key.clone())
            .collect()
    }

    // Search keys containing pattern
    fn search(&self, pattern: &str) -> Vec<&VaultEntry> {
        self.entries
            .iter()
            .filter(|e| e.key.contains(pattern))
            .collect()
    }

    // Find first matching key
    fn find_by_key(&self, key: &str) -> Option<&VaultEntry> {
        self.entries
            .iter()
            .find(|e| e.key == key)
    }

    // Count entries with value length > N
    fn count_long_values(&self, min_len: usize) -> usize {
        self.entries
            .iter()
            .filter(|e| e.value.len() > min_len)
            .count()
    }

    // Total size of all values
    fn total_value_bytes(&self) -> usize {
        self.entries
            .iter()
            .map(|e| e.value.len())
            .sum()
    }

    // Check if any entry has empty value
    fn has_empty_value(&self) -> bool {
        self.entries
            .iter()
            .any(|e| e.value.is_empty())
    }

    // Sorted keys (alphabetically)
    fn sorted_keys(&self) -> Vec<String> {
        let mut keys = self.list_keys();
        keys.sort();
        keys
    }

    // First N entries
    fn first_n(&self, n: usize) -> Vec<&VaultEntry> {
        self.entries.iter().take(n).collect()
    }

    // Fold — accumulate (name: key=value ; key=value)
    fn summary(&self) -> String {
        self.entries
            .iter()
            .map(|e| format!("{}={}", e.key, e.value))
            .collect::<Vec<_>>()
            .join("; ")
    }

    // Enumerate — number entries (1, 2, 3, ...)
    fn numbered_list(&self) -> Vec<String> {
        self.entries
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}. {} = {}", i + 1, e.key, e.value))
            .collect()
    }
}

fn main() {
    let mut vault = Vault::new();
    vault.put("db_password", "hunter2");
    vault.put("api_key", "sk_live_abc123");
    vault.put("session_token", "xyz999");
    vault.put("empty_key", "");

    // --- list_keys ---
    println!("=== list_keys ===");
    println!("{:?}", vault.list_keys());

    // --- search ---
    println!("\n=== search 'key' ===");
    for e in vault.search("key") {
        println!("  {} = {}", e.key, e.value);
    }

    // --- find_by_key ---
    println!("\n=== find_by_key 'db_password' ===");
    match vault.find_by_key("db_password") {
        Some(e) => println!("  found: {} = {}", e.key, e.value),
        None => println!("  not found"),
    }
    println!("  'missing': {:?}", vault.find_by_key("missing").map(|e| &e.value));

    // --- count_long_values ---
    println!("\n=== count_long_values(>5) ===");
    println!("  count: {}", vault.count_long_values(5));

    // --- total_value_bytes ---
    println!("\n=== total_value_bytes ===");
    println!("  total: {} bytes", vault.total_value_bytes());

    // --- has_empty_value ---
    println!("\n=== has_empty_value ===");
    println!("  {}", vault.has_empty_value());

    // --- sorted_keys ---
    println!("\n=== sorted_keys ===");
    println!("{:?}", vault.sorted_keys());

    // --- first_n ---
    println!("\n=== first_n(2) ===");
    for e in vault.first_n(2) {
        println!("  {} = {}", e.key, e.value);
    }

    // --- summary ---
    println!("\n=== summary ===");
    println!("  {}", vault.summary());

    // --- numbered_list ---
    println!("\n=== numbered_list ===");
    for line in vault.numbered_list() {
        println!("  {}", line);
    }

    // --- CLOSURE with capture ---
    println!("\n=== closure with capture ===");
    let prefix = "KEY";
    let format_key = |k: &str| format!("{}:{}", prefix, k);
    println!("  {}", format_key("db_password"));

    // --- CHAINING ---
    println!("\n=== chaining ===");
    let long_keys: Vec<String> = vault
        .list_keys()
        .into_iter()
        .filter(|k| k.len() > 8)
        .map(|k| k.to_uppercase())
        .collect();
    println!("  long keys: {:?}", long_keys);
}

