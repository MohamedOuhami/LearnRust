fn main() {
    learn_control_flow();
}

fn learn_control_flow() {
    let number = 3;

    if number > 5 {
        println!("The number is bigger than 5");
    } else {
        println!("The number is less or equal to 5")
    }

    // Because if is an expression, we can assign the outcome of It to a variable
    // The both arms must be of the same type

    let condition = true;
    let number = if condition { 5 } else { 6 };

    println!("The value of the number is {number}");

    let mut i = 0;
    // Repetition with 'loop' to execute a block of code infinitely or until we break it
    let result = loop {
        i += 1;
        println!("The value of i {i}");
        if i == 10 {
            break i;
        }
    };

    println!("Finished the loop with the result {result}");

    // We can even put labels on loops
    let mut count = 0;

    'counting_up: loop {
        println!("count = {count}");

        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");

            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }

    println!("End count = {count}");

    // While loops
    let mut number = 3;

    while number != 0 {
        println!("{number}!");
        number -= 1;
    }

    println!("LIFTOFF!!");

    // For loops
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("The value is {element}");
    }

    // If we wanted to reverse the range, we use the rev function
    for number in (1..4).rev() {
        println!("{number}");
    }
}
