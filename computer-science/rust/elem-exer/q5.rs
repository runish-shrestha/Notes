// The program that you create for this exercise will begin by reading the cost of a meal
// ordered at a restaurant from the user. Then your program will compute the tax and
// tip for the meal. Use your local tax rate when computing the amount of tax owing.
// Compute the tip as 18 percent of the meal amount (without the tax). The output from
// your program should include the tax amount, the tip amount, and the grand total for
// the meal including both the tax and the tip. Format the output so that all of the values
// are displayed using two decimal places.

use std::io;

fn get_number_from_user(prompt: &str) -> f64 {
    println!(prompt);

    let mut input = String::new();

    io::stdin()
        .read_line(input)
        .expect("Error reading input");

    let input: f64 = input
        .trim()
        .parse()
        .expect(&format("{input:.?} couldn't be turned into a number"));

    return input;
}

fn percentage_transform(input : f64) -> f64 {
    let percentage : f64 = input / 100.;
    return percentage;
}

fn compute_tax(bill: f64, tax_rate: f64) -> f64 {
    return bill * tax_rate;
}

fn compute_tip(bill: f64, tip_rate: f64) -> f64 {
    return bill * tip_rate;
}

fn print_bill(bill : f64, tax_rate : f64, tip_rate : f64) {
    let total_tax = compute_tax(bill, tax_rate);
    let total_tip = compute_tip(bill, tip_rate);
    let total_bill = bill + total_tax + total_tip;

    println!("Bill: ${bill:.2}");
    println!("Tax Rate: {tax_rate:.2}");
    println!("Tip Rate: {tip_rate:.2}");
    println!("Total Tax: ${total_tax:.2}");
    println!("Total Tip: ${total_tip:.2}");
    println!("Total Bill: ${total_bill:.2}");
}

fn main() {
    let bill = get_number_from_user("Enter the bill amount: ");
    let tax_rate = percentage_transform(7f64);
    let tip_rate = percentage_transform(18f64);

    print_bill(bill, tax_rate, tip_rate);
}
