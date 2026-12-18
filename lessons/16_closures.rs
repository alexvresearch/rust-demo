fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

fn main() {
    let offset = 10;
    let add_offset = |x| x + offset; // captures offset
    println!("{}", apply(add_offset, 5));

    let mut count = 0;
    let mut bump = || count += 1;
    bump();
    bump();
    println!("count {count}");
}
