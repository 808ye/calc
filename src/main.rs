use std::io;

// read user input
fn read_input() -> i32{
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("error reading line");
    input.trim().parse().expect("invalid literal")
}


fn select() -> String{
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("error reading");
    input.trim().parse().expect("invalid literal")
    }
fn main() {

    println!("value of x");
    let x = read_input();

    println!("value of y");
    let y = read_input();

    println!("select operator (+,-,/,*)");
    let op = select();

    if op == "sum" || op == "+" {
        let result: i32 = x + y;
        println!("{} + {} = {}", x, y, result);
    } else if op == "sub" || op == "-" {
        let result: i32 = x - y;
        println!("{} - {} = {}", x, y, result);
    } else if op == "mul" || op == "*" {
        let result: i32 = x * y;
        println!("{} * {} = {}", x, y, result);
    } else if op == "div" || op == "/" {
        if x == 0 {
            println!("cannot divide by 0");
        } else {
            let result: i32 = x / y;
        println!("{} / {} = {}", x, y, result);
        }
    } else {
        println!("invalid operator");
    }
}
