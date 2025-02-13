use std::io::{self, Write};
use std::{env, path::Path, process::Command, str::Split};

fn handle_exit<'a, T>(mut tokens: T)
where
    T: Iterator<Item = &'a str>,
{
    let status: i32;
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
}

fn handle_echo<'a, T>(tokens: T)
where
    T: Iterator<Item = &'a str>,
{
    for arg in tokens {
        print!("{} ", arg);
    }

    println!();
}

fn exist_in_path(cmd: &str, path_dirs: Split<'_, &str>) -> Option<String> {
    for path in path_dirs {
        let p = Path::new(path).join(cmd);
        if p.exists() {
            return Some(path.to_string());
        }
    }

    None
}

fn handle_type<'a, T>(mut tokens: T, path_dirs: Split<'_, &str>)
where
    T: Iterator<Item = &'a str>,
{
    let builtins = Vec::from(["echo", "exit", "type", "pwd"]);
    let next_cmd = tokens.next().unwrap();
    let exists = exist_in_path(next_cmd, path_dirs);

    if builtins.contains(&next_cmd) {
        println!("{} is a shell builtin", next_cmd);
        return;
    }

    match exists {
        Some(path) => {
            println!(
                "{} is {}",
                next_cmd,
                Path::new(&path).join(next_cmd).to_str().unwrap()
            );
        }
        None => {
            println!("{}: not found", next_cmd);
        }
    }
}

fn main() {
    loop {
        // Uncomment this block to pass the first stage
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let stdin = io::stdin();
        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();

        let mut args = input.split_whitespace();
        let path_env = env::var("PATH").unwrap();
        let path_dirs = path_env.split(":");

        if let Some(cmd) = args.next() {
            if cmd == "exit" {
                handle_exit(args);
            } else if cmd == "echo" {
                handle_echo(args);
            } else if cmd == "type" {
                handle_type(args, path_dirs);
            } else if cmd == "pwd" {
                let current_dir = env::current_dir().unwrap();
                println!("{}", current_dir.display());
            } else {
                let exists = exist_in_path(cmd, path_dirs);

                let dir = match exists {
                    Some(p) => p,
                    None => {
                        println!("{}: not found", cmd);
                        continue;
                    }
                };

                let output = Command::new(cmd)
                    .args(args)
                    .current_dir(dir)
                    .output()
                    .expect("Failed to execute command");

                print!("{}", String::from_utf8(output.stdout).unwrap());
            }
        }
    }
}
