fn main() {
    another_function(4);

    let x = five();
    print!("The value of x is {x}");
}

fn another_function(x: i32) {
    println!("The value of x is {x}")
}

fn five() -> i32 {
    5 // If you add a semicolon, It will give an error, because it becomes a statement, and will return the unit type(), so It will be a mismatch type
}
