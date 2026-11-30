fn main() {
    // Variables Section
    learn_variables();

    // DataTypes section
    learn_datatypes();
}

fn learn_variables() {
    // Variables
    // We can create variables like this
    let x = 5;
    println!("The value of x is : {x}");

    // By default, variables are immutable, so defining them like this is not permissible
    // x = 6;
    //
    // If we wanted to put changes to variables, we need to make them mutable
    let mut y = 5;
    println!("The value of y is {y}");

    // We then put the changes we want
    y = 6;
    println!("The new value of y is {y}");

    // We also have constants
    const MYCONST: u32 = 40;
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    // This one is called a constant expression, which is an expression that evaluated at compile-time

    // There is also the principle of shadowing
    // We can set new values to a variables, by setting a new variable with the same name
    let z = 5; // So far, the variable is immutable

    let z = z + 1; // We create a new function with the same name, It SHADOWS the z variable

    // The shadowing only takes effect in the scope It is in
    {
        let z = z * 3;
        println!("The value of z in the inner scope : {z}") // This will give 18
    }

    println!("The  value of z in the outer scope : {z}") // This will give 6
}

fn learn_datatypes() {
    // Set a scalar variable of type integer
    // let x: i32 = 5;

    // We can even base the size on the architecture of the system
    // let y: usize = 2; // u is for unsigned, so It will always be positive, i is for signed if the varible can be negative

    // Floats
    // let z: f32 = 2.0;

    // Numerical operations
    let sum = 5 + 10; // Addition
    let difference = 10 - 5; // Substraction
    let product = 2 * 2; // Multiplication
    let quotient = 56.9 / 32.2;
    let truncated = -5 / 3; // Results in -1, as an int / int is an int
    let remainder = 43 % 5;

    // Booleans
    let t = true;
    let f: bool = false;

    // Character type
    let c = 'C';
    let d: char = 'D';

    // Compound Types
    // Tuple Type
    let tup: (i32, f64, bool) = (500, 6.4, true);

    // To deconstruct a tuple, we use patterm matching
    let (x, y, z) = tup;

    println!("The value of x is {x} - y is {y} - z is {z}");

    // Or If we want to reach a specific element, we use the indexes
    let first_element = tup.0;
    println!("The value of the first element is {first_element}");

    // Create an array
    let my_array = [1, 2, 3, 4, 5];
    // With explicit typing
    let second_array: [i32; 5] = [1, 2, 4, 5, 5]; // i32 is the type and 5 is the length
    // If we want to specify an array with one value repeated several times
    let repeated_values: [i32; 5] = [3; 5];

    // To access elements in an array, we use indexing
    let first = repeated_values[1]; // Second element
    let second = second_array[0];
}
