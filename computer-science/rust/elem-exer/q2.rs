// Write a program that asks the user to enter the width and length of a room. Once
// the values have been read, your program should compute and display the area of the
// room. The length and the width will be entered as floating point numbers. Include
// units in your prompt and output message; either feet or meters, depending on which
// unit you are more comfortable working with.

use std::io;

fn ask_quantity(quantity: &str, unit: &str) -> f64 {
    // Asks for {quantity} in the stated {unit} and then 
    // returns f64 of the user's input
    println!("Enter {quantity} ({unit}): ");

    let mut measure = String::new();

    io::stdin()
        .read_line(&mut measure)
        .expect("Error when reading {quantity} from user.");

    let measure: f64 = measure
        .trim()
        .parse()
        .expect("{quantity} is not a valid quantity");

    return measure;
}

fn compute_rectangle_area(length: f64, width: f64) -> f64 {
    // Computes the area, assumes unitless inputs, so handle units before
    let area = length * width;
    return area;
}

fn main() {
    println!("Enter the dimensions of the room");

    const UNIT : &str = "m";

    let length = ask_quantity("length", UNIT);
    let width = ask_quantity("width", UNIT); 

    let area = compute_rectangle_area(length, width);

    println!("The area of the room = {area:.4} {UNIT}^2");
}
