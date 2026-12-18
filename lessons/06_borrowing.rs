fn len(s: &str) -> usize {
    s.len()
}

fn push_bang(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    println!("len {}", len(&s));
    push_bang(&mut s);
    println!("{s}");
}
