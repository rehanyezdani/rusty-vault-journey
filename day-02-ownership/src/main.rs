// Copy vs Move
fn exp1() {
    let x = 5;
    let y = x;
    println!("Copy: x = {}, y = {}", x,y);


 let s1 = String::from("Valut-key");
 let s2 = s1;
 println!("Move: s2={}",  s2);

}

 //Clone
fn exp2() {
    let s1 = String::from("secret");
    let s2 = s1.clone();
    println!("Clone: s1={}, s2={}", s1, s2);
}

// Borrwing
 fn exp3 () {
    let s = String::from("Borrowed");
    let len = length_of(&s); // Pass a reference to s
    println!("Borrowing: The length of '{}' is {}", s, len);
 }

 fn length_of(s: &String) -> usize {
    s.len()
 }


// Mutable Borrow
 fn exp4 () {
    let mut s = String::from("Rust");
    append_exclamation(&mut s); // Pass a mutable reference to s
    println!("Mutable Borrow: {}", s);
 }
 fn append_exclamation(s: &mut String)
{
    s.push_str("!");
}

// Function Ownership Move
fn exp5() {
    let s = String::from("consumed");
    takes_ownership(s); // s is moved into the function

}
 fn takes_ownership(s: String) {
    println!("Function Ownership: {}", s);
 }


 fn main() {
    exp1();
    exp2();
    exp3();
    exp4();
    exp5();
    println!("\nAll parts ran successfully!");
 }
