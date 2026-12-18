fn main() {
    for n in 1..=15 {
        let s = if n % 15 == 0 {
            "fizzbuzz".to_string()
        } else if n % 3 == 0 {
            "fizz".to_string()
        } else if n % 5 == 0 {
            "buzz".to_string()
        } else {
            n.to_string()
        };
        println!("{s}");
    }
}
