fn main() {
    println!("Learning Ownership");

    // Each variable lives in its own scope
    let s = "hello";

    {
        // This is a completely different variable
        let s = "hello2";
        // println!("{s}");
    }

    // println!("{s}");

    // We would need a type that doesn't have a known fixed size, like String
    let mut example: String = String::from("Hello World");
    // We can mutate the variable
    example.push_str(", test");

    println!("{}", example);

    // When we do String::new() or String::from(), we request memory from the memory allocator
    // And In Rust, a variable goes out of memory once the variable that owns it goes out of scope
    // A function called drop goes, and sweeps the value from the memory

    // A variable and data interacting with Move
    let x = 5;
    let y = x;
    // As integers are simple values, the value is just copied into y
    // If we took the same example with Strings, hhh things go south real quick
    let x = String::from("Hello");
    let y = x;
    // Because String live in the heap, creating the value returns a pointer to the value, not the value itself
    // So, we did y = x, y also now have the pointer to the value
    // To avoid double free memory, x is no longer considered valid
    // This will not work and will say that you have borrowed a moved value as the value moved from x to y,
    //  println!("{:?}", x);
    //
    // Variable and Data Interacting with Clone
    // If we want to DEEP copy from the heap, instead of moving or shallow copying, we use Clone
    //
    let s1 = String::from("Test");
    let s2 = s1.clone();

    println!("s1 : {}, s2 : {}", s1, s2);
    // Cloning is a bit expensive, and it's best to avoid to the most
    //
    // Stack Only Data : Copy
    // Any variable that is put in the stack does not get moved, but gets deep copied, as the copying is not that expensive and easy to do
    // like in integers, chars,tuples of simple types etc...
    //
    //
    // Ownership and functions
    // Even function takes ownership of the variables
    //
    //
    let s = String::from("Test");

    takes_ownership(s);

    // this will not work as it tells you that s has been moved inside the takes_ownership, and it ended with its scope
    // println!("{}", s);
    let i2 = 32;
    makes_copy(i2);
    println!("{}", i2); // This will work fine as i2 is simple, and it gets deep copied

    // Return value and Scope
    // Returning values can also transfer ownership
    let my_string = gives_ownership();
    println!("{}", my_string);

    let s = String::from("Test");
    let s2 = takes_and_gives_ownership(s);
    // here we gave ownership of s to the function, and we took the ownership of s2
    //
    //
    // References and Borrowing
    // If we don't a function or a variable to take ownership of the function, we use references
    //
    let mut s = String::from("Hello");
    let size = calculate_length(&s);
    println!("{}", size);

    // This act of referencing is called Borrowing
    //
    // If we want to change the content of this reference value, we need a mutable reference
    add_an_s(&mut s);

    // One thing though, the moment you set a mutable reference to a variable, you can have no other references to that value
    let s2 = &mut s;
    // let s3 = &mut s;

    // println!("{},{}", s2, s3);
    // Dangling references
    //
    // In other languages, there is the risk that pointers will point to a location that was given to someone else
    //
    // let reference_to_nothing = dangle();
    // Compiling would give the fucking messgae expected named lifetime parameter
    //
    let reference_to_something = not_dangle();

    // The slice type
    // Slices lets you reference a contiguous sequences of elements in a collection
    // Slices are references, so they are not owned
    //
    let mut s = String::from("Test");
    let word = first_word(&s);

    // Because we return the usize from the first_word, it becomes a separate value
    // So when we clear the s, word still have a value, which becomes obsolete
    s.clear();

    // To avoid this, Rust comes up with String Slices
    // A String slice is a reference to a contiguous sequence of elements of a String
    //
    let s = String::from("Hello world");

    let hello = &s[0..5];
    let world = &s[6..11];

    let slice = &s[0..3];
    let slice = &s[..3]; // Same as the one above, we can omit the 0

    let slice = &s[3..]; // If we want to from position 3 to the last byte of the string

    println!("{} {}", hello, world);

    // We get the good first word
    let s = String::from("Hello World");

    let word = good_first_word(&s);

    println!("First word {}", word);
    // This will give an error, as clear implicitely takes a mutable reference, and we already have an immutable reference at good_first_word(&s)
    // s.clear();
    //
    // Slicing can also be done on other types
    let a = [1, 2, 3, 4];
    let b = &a[..3];
}

fn good_first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            &s[..i];
        }
    }

    &s[..]
}

fn first_word(s: &String) -> usize {
    // We want to see whether a character is a space, so we turn our string into bytes
    let bytes = s.as_bytes();

    // Create an iterator over the bytes, and put an enumator around It to get the index and a reference to the value
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    // If there is no space, just return the length of the string
    s.len()
}
//
// fn dangle() -> &String {
//     let s = String::from("Hello");
//
//     &s
//     // because references have no owners, s will be dropped and not borrowed, so it will be dropped and &s is dangling haha
// }

// This would be the correct approach
fn not_dangle() -> String {
    let s = String::from("Hello");

    s
}

fn add_an_s(s: &mut String) {
    s.push_str("Test");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn gives_ownership() -> String {
    let my_string = String::from("Test");

    // The ownership of my_string is giving to the variable that it be affected to
    my_string
}
fn takes_ownership(my_var: String) {
    println!("{}", my_var);
}

fn takes_and_gives_ownership(s1: String) -> String {
    let s2 = String::from("Test2");

    s2
}

fn makes_copy(my_var: i32) {
    println!("{}", my_var);
}
