fn main() {
    // We can create a String from a string literal using the from function
    let mut s = String::from("hello");
    let s2 = "foo";

    // Unlike string literals, s can be mutated
    s.push_str(", V01D");

    println!("{}", s);

    // Variables and Data Interacting With Move
    // This is simple, x takes the value 5, and then we do a copy of the value in x, and put it in y
    let x = 5;
    let y = x;

    // A String on the other hand is another story
    let mut s1 = String::from("foo");
    let s2 = s1;

    println!("{}", s2);
    // println!("{}", s1); This will not work, because s1 was moved into s2 ( Shallow Copy )
    s1 = String::from("thanks"); // The value foo was removed from the heap

    // Variables and Data Interacting with Clone
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {},s2 = {}", s1, s2);

    let s = String::from("Hello");
    let mut my_int = 32;

    // The Takes_ownership now takes ownership of the variable s, and It is no longer valid in the main scope
    takes_ownership(s);
    makes_copy(my_int);

    // If I were to print s here, It will not work
    // As s is now moved to the takes_ownership function
    // println!("{}", s);
    //
    let s1 = gives_ownership(); // gives_ownership moves its return value into s1
    let s2 = String::from("Hello"); // s2 comes into scope

    let s3 = takes_and_gives_back(s2);
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}

fn gives_ownership() -> String {
    let some_string = String::from("yours"); // some_string comes into scope

    some_string
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string
}
