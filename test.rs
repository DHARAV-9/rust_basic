/*fn main() {
    let name = "dharav";
    let mut age = 22;
    age = 23;
    const MAX_AGE: u32 = 100;
    println!("{name} is {age} (MAX: {MAX_AGE})")
}
fn main(){
    let  x: i32 =72;
    let pi: f64 =3.14;
    let is_ok: bool = true;
    let letter: char = 'd';
    let word: &str = "bhatt";
    println!("{x} {pi} {is_ok} {letter} {word}");
}*/

fn main () {
    greet("dharav");
    let sum = add(40, 20);
    println!("sum is: {sum}")
}

fn greet (name: &str) {
    println!("hello, {name}")
}

fn add (a: i32, b: i32) -> f64 {
    (a - b).into()
}