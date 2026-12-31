use std::io;

fn main () {
    let mut input_a = String::new();
    println!("Enter first number (a):");
    io::stdin()
    .read_line(&mut input_a)
    .expect("Failed to read input");
let a: f64 = input_a.trim().parse().expect("Failed to parse");

let mut input_b = String::new();
println!("Enter second number (b):");
io::stdin()
.read_line(&mut input_b)
.expect("Failed to read input");
let b: f64 = input_b.trim().parse().expect("Failed to parse");

let mut op =String::new();
println!("What do yo you want to do? (+, -, *, /, %):");
io::stdin()
    .read_line(&mut op)
    .expect("Failed to read input");
let op = op.trim();

match op {
    "+" => println!("Result: {}", a+b),
    "-" => println!("Result: {}", a-b),
    "*" => println!("Result: {}", a*b),
    "/" => {
        if b != 0.0{
            println!("Result: {}", a/b);
        }else{
            println!("Error: cannot devide by zero");
        }
    }
    "%" => {
        if b != 0.0{
            println!("Result:{}", a%b);
        }else {
            println!("Error ; cannot find remainder of zero!");
        }
    }
    _ => println!("Invalid operator! Please use +, -, *, /, or %"),
}
}