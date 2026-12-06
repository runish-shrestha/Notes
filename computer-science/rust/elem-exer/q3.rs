// Create a program that reads the length and width of a farmer’s field from the user in
// feet. Display the area of the field in acres.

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

fn sq_feet_to_acres(area_in_feet: f64) -> f64 {
    const CONVERSION_FACTOR: f64 = 1. / 43560.;
    let area_in_acres = area_in_feet * CONVERSION_FACTOR;
    return area_in_acres;
}

fn main() {
    println!("Enter the dimensions of the field in feet");

    const UNIT: &str = "feet";
    let length = ask_quantity("length", UNIT);
    let width = ask_quantity("width", UNIT);

    let area_in_feet = compute_rectangle_area(length, width);
    let area_in_acres = sq_feet_to_acres(area_in_feet);

    println!("The area of the field = {area_in_acres:.4} acres");
}
