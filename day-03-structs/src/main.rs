#[derive(Debug)]
struct ValutEntry {
    key: String,
    value: String,
}
impl ValutEntry {
    fn new(key: &str, value: &str) -> ValutEntry {
        ValutEntry {
            key: key.to_string(),
            value: value.to_string(),
        }
    }

    fn summary(&self) -> String {
        format!("{}: {}", self.key, self.value)
    }

    fn total_length(&self) -> usize {
        self.key.len() + self.value.len()
    }

    fn update_value(&mut self, new_value: &str){
        self.value = new_value.to_string();
    }

    fn into_pair(self) -> (String, String) {
        (self.key, self.value)
    }
}
fn main() {
    let mut entry = ValutEntry::new("db_password", "hunter2");
    println!("Created entry: {:?}", entry);

    println!("Summary: {}", entry.summary());
    println!("Total length: {}", entry.total_length());

    entry.update_value("hunter3");
    println!("After update: {}", entry.summary());

    let (k , v) = entry.into_pair();
    println!("Consumed: key:{} value:{}", k, v);
}
