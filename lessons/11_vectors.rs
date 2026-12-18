fn main() {
    let mut v = vec![3, 1, 2];
    v.push(5);
    v.sort();
    println!("{v:?}, len {}", v.len());
    if let Some(last) = v.last() {
        println!("last {last}");
    }
}
