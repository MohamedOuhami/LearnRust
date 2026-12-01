fn main() {}

fn match_arms() {
    let x = 32;
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}
