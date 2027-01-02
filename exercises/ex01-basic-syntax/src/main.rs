fn main() {
    let x = 5;
    println!("The value of x is {x}");
    // x = 6; // INVALID! Cannot assign twice to immutable 'x'.
    println!("The value of x is {x}");

    let mut y = 5;
    println!("The value of y is {y}");
    y = 6;
    println!("The value of y is {y}");

    // Constant value evaluated at compile time
    const SECONDS_IN_HOUR: u32 = 60 * 60 * 1;

    println!("Seconds in an hour: {SECONDS_IN_HOUR}");

    // Shadowing:
    let var = 5;
    let var = var + 1;
    {
        let var = var * 2;
        println!("var = {var}");
    }
    println!("var = {var}");
}
