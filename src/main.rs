#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        // Uncomment this block to pass the first stage
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let stdin = io::stdin();
        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();

        let mut tokens = input.split_whitespace();
        let command = tokens.next().unwrap();
        let status: i32;

        if command == "exit" {
            match tokens.next().unwrap().parse::<i32>() {
                Ok(n) => {
                    status = n;
                }
                Err(e) => {
                    status = 1;
                    println!("Got error: {}", e)
                }
            }
            std::process::exit(status);
        } else if command == "echo" {
            for arg in tokens {
                print!("{} ", arg);
            }

            println!();
        } else {
            println!("{}: command not found", input.trim());
        }
    }
}
