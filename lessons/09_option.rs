fn first_even(v: &[i32]) -> Option<i32> {
    v.iter().copied().find(|n| n % 2 == 0)
}

fn main() {
    match first_even(&[1, 3, 4, 7]) {
        Some(n) => println!("found {n}"),
        None => println!("none"),
    }
    let missing = first_even(&[1, 3]).unwrap_or(-1);
    println!("default {missing}");
}
