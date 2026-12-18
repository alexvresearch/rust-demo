fn takes(s: String) -> usize {
    s.len()
}

fn main() {
    let a = String::from("owned");
    let b = a; // a is moved into b
    // println!("{a}"); // error: a was moved
    let n = takes(b.clone()); // clone keeps b usable
    println!("{b} has {n} bytes");
}
