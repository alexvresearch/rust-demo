fn main() {
    let squares_of_odds: Vec<u32> = (1..=10).filter(|n| n % 2 == 1).map(|n| n * n).collect();
    let total: u32 = squares_of_odds.iter().sum();
    println!("{squares_of_odds:?} sum {total}");
}
