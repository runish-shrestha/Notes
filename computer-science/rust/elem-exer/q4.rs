// In many jurisdictions a small deposit is added to drink containers to encourage people
// to recycle them. In one particular jurisdiction, drink containers holding one liter or
// less have a $0.10 deposit, and drink containers holding more than one liter have a
// $0.25 deposit.
// Write a program that reads the number of containers of each size from the user.
// Your program should continue by computing and displaying the refund that will be
// received for returning those containers. Format the output so that it includes a dollar
// sign and always displays exactly two decimal places.

use std::io;

const LESS_CONVERSION: f64 = 0.10;
const MORE_CONVERSION: f64 = 0.25;

fn compute_refund(num_less: u64, num_more: u64) -> f64 {
    let less_refund = (num_less as f64) * LESS_CONVERSION;
    let more_refund = (num_more as f64) * MORE_CONVERSION;
    let total_refund = less_refund + more_refund;
    return total_refund;
}

fn print_refund(num_less: u64, num_more: u64) {
    let total_refund = compute_refund(num_less, num_more);
    println!("Total refund: ${total_refund:.2}");
}

fn read_number(prompt: &str) -> u64 {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Error in reading input");

    let input: u64 = input.trim().parse().expect(&format!(
        "{:?} couldn't be converted to a number",
        input.trim()
    ));

    return input;
}

fn main() {
    let num_less = read_number("Enter the number of bottles at or under a liter");
    let num_more = read_number("Enter the number of bottles over a liter");

    print_refund(num_less, num_more);
}
