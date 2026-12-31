/*
fn main() {
    let age = 18;

    if age >= 18 {
        println!("adult");
    } else if age >= 13{
        println!("teen");
    } else {
        println!("child");
    }
}
*/
use std::io;

fn main() {
    let mut name = String::new();
    println!("enter your name:");
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read name");
    let name = name.trim();

    let mut age_input = String::new();
    println!("enter your age:");
    io::stdin()
        .read_line(&mut age_input)
        .expect("Failed to read age");
    let age: u32 = age_input.trim().parse().expect("Please enter a valid number");

    if age >= 18 {
        println!("{name} is an adult");
    } else if age >= 13 {
        println!("{name} is a teen");
    } else {
        println!("{name} is a child");
    }
}

