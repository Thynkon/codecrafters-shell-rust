#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs::exists, path::Path};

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

        let builtins = Vec::from(["echo", "exit", "type"]);
        let path_env = env::var("PATH").unwrap();
        let path_dirs = path_env.split(":");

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
        } else if command == "type" {
            let next_cmd = tokens.next().unwrap();
            let mut exists = false;

            if builtins.contains(&next_cmd) {
                println!("{} is a shell builtin", next_cmd);
                continue;
            }

            for path in path_dirs {
                let p = Path::new(path).join(next_cmd);
                // println!("PATH: {:?}", p);
                if p.exists() {
                    let abs_path = p.canonicalize().unwrap_or(p.clone()); // Get absolute path or fallback to `p`
                    exists = true;
                    println!("{} is {}", next_cmd, abs_path.display());
                    break;
                }
            }

            if !exists {
                println!("{}: not found", next_cmd);
            }
        } else {
            println!("{}: command not found", input.trim());
        }
    }
}
