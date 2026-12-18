fn main() {
    let x = 5; // immutable by default
    let mut y = 10;
    y += x;
    let x = x * 2; // shadowing makes a new binding
    println!("x = {x}, y = {y}");
}
