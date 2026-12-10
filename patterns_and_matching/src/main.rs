fn main() {
    println!("Let's start learning matching and patterns");

    // Match arms
    // match expresions are defined as the keyword mtch, a value to match on, and one or more arms that consist of a pattern and an expression to run if the value matches that arm's pattern
    //

    let x = 2;
    // match x {
    //     None => None,           // If It's none, return None
    //     Some(i) => Some(i + 1), // If It's Some with value, return a Some with value i + 1
    //     // The things is that the expressions must match any possible value and so we need to add what will match If It's not None and not an integer i
    //     _ => 0,
    // }
    //
    // Let statements
    //
    // If we take the let statements, it is itself is a pattern
    //
    let x = 5;
    // Here we are trying to match the value 5 to a pattern of x, so it x takes 5
    // Because the pattern x is simple, it just says bind everything to the variable x
    // This will look much clearer for this example
    let (x, y, z) = (1, 2, 3);
    println!("{}-{}-{}", x, y, z);

    // If you were to take this example
    // let (x,y) = (1,2,3); // It would give an error, because the pattern does not match the expression
    // We would need to ignore one of the variables to make It work
    let (x, y, _) = (1, 2, 3);

    println!("{}-{}", x, y);

    // COnditional if let expressions
    // There is a simpler way to write a match expression that can only match one thing, and it is if let

    let favorite_color: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse();

    // The if let gives you the opportunity to have difference conditions that are not related
    if let Some(color) = favorite_color {
        println!("Using your favorite color, {color} as the background");
    } else if is_tuesday {
        println!("Tuesday is green day!");
        // If let can also create new variables that might shadow other variables like age does here, where It goes from the Resutl<u8,_> to u8
    } else if let Ok(age) = age {
        if age > 30 {
            println!("Using purple as the background color");
        } else {
            println!("Using orange as the background color");
        }
    } else {
        println!("Using blue as the backgrund color");
    }

    // Refutability
    // Patterns come in 2 forms : Refutable and Irrefutable
    // Patterns that will match for any possible value passed are irrefutable
    // like let x = 5;
    //
    // On the contrary, we have Some(x) which might not match, and It is called refutable
    //
    // A more detailed example of matching
    let x = Some(5);
    let y = 10;

    match x {
        // This will not match
        Some(50) => println!("Got 50"),
        // But this will, the issue is that the new y here is 5, because x will amtch Some(5)
        Some(y) => println!("Match, y = {y}"),
        _ => println!("Defauly case,x = {x:?}"),
    }

    // y returns to being 10
    println!("At the end, x = {x:?}, y = {y:?}");

    // To match multiple patterns
    let x = 1;

    match x {
        1 | 2 => println!("one or two"),
        3 => println!("three"),
        _ => println!("anything"),
    }

    // Matching ranges of value with ..=
    //
    let x = 5;

    match x {
        1..=5 => println!("One through five"),
        _ => println!("something else"),
    }
}
