fn takes_ownership(s: String) {
    println!("{}", s);
} // s yahan drop ho jaata hai

fn main() {
    let s = String::from("vault");
    takes_ownership(s);       // s MOVE ho gaya
    // println!("{}", s);     // ❌ ERROR: s yahan invalid
}
