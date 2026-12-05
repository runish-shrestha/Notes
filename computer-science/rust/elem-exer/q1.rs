// Write a program that asks the user to enter his or her name. The program should
// respond with a message that says hello to the user, using his or her name.

use std::io;

fn greet_user(user_name : String) {
    println!("Hello {user_name}!");
}

fn main() {
    println!("Enter your name: ");

    let mut user = String::new();
    
    io::stdin()
        .read_line(&mut user)
        .expect("Couldn't read input");

    user = user.trim().to_string();
    greet_user(user);
}
