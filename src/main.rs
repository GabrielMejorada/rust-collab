use std::io;

struct User{
    username:String,
    password:String,
}

fn main() {
    println!("Welcome to our simple login!");
    println!("Type 1 to sign-up"); //TODO: Make sign-up feature
    println!("Type 2 to sign-in");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let num: i32 = input.trim().parse().expect("Not a number");

    match num{
        1 => sign_up(),
        _ => println!("Invalid option")
    }
}

fn sign_up(){
    println!("This works!");
}