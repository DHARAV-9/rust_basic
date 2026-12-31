# rust_basic

A collection of beginner Rust programs and practice exercises written while learning the fundamentals of the Rust programming language.

What I'm Learning
- Variables & Constants: `let`, `mut`, and `const`
- Scalar & Compound Data Types: `i32`, `u32`, `f64`, `bool`, `char`, `&str`, `String`, tuples, and arrays
- Functions: Parameters, return types (`->`), and implicit returns
- Control Flow: `if` / `else if` / `else`, `match`, `for`, `while`, and `loop`
- User Input & Error Handling: `std::io`, `read_line()`, `.trim()`, `.parse()`, and `.expect()`

Programs Included
- `if_else.rs` (Age Category Checker): Prompts for a user's name and age, then classifies them as a child, teen, or adult.
- `calculator.rs` (CLI Calculator): Reads two numbers and an operator (`+`, `-`, `*`, `/`, `%`) and outputs the result with zerodivision checks.

Prerequisites
Install Rust (`rustc` and `cargo`)

How to Run
Compile and run any single `.rs` file directly with `rustc`:

bash
rustc --edition 2024 if_else.rs
./if_else
