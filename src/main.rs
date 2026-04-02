use std::io;

struct User{
    username:String,
    password:String,
}

fn main() {
    let mut users: Vec<User> = Vec::new();

    println!("Welcome to our simple login!");
    println!("Type 1 to sign-up"); 
    println!("Type 2 to sign-in");
    println!("Type 3 to reset password");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let num: i32 = input.trim().parse().expect("Not a number");

    match num{
        1 => sign_up(&mut users),
        _ => println!("Invalid option");
    }
}

fn sign_up(users: &mut Vec<User>){
    let mut username = String::new();
    let mut password = String::new();

    println!("Enter your desired username");
    io::stdin().read_line(&mut username).unwrap();
    let username = username.trim().to_string();

    println!("Enter desired password");
    io::stdin().read_line(&mut password).unwrap();
    let password = password.trim().to_string();

    users.push(User{username, password});

    println!("User created: {}", users[0].username);
}

fn sign_in(users: &mut Vec<User>){
    let mut username = String::new();
    let mut password = String::new();

    println!("Enter your desired username");
    io::stdin().read_line(&mut username).unwrap();
    let username = username.trim().to_string();

    println!("Enter desired password");
    io::stdin().read_line(&mut password).unwrap();

    let found = users.iter().find(|u| u.username == username && u.password == password);

    match found{
        Some(_) => println!("You logged in."),
        _ => println!("Failed."),
    }
}

fn when_logged_in(){
    // Make delete function
}

fn reset_password(){
     // reset or change password
}

