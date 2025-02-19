use std::error::Error;
use std::process::Command;
use std::{env, path::Path};

#[derive()]
pub enum Cmd {
    Exit(i32),
    Echo(Vec<String>),
    Type(String),
    Pwd(),
    Cd(String),
    NotBuiltin(String, Vec<String>),
}

impl TryFrom<String> for Cmd {
    type Error = Box<dyn Error>;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let args: Vec<String> = s.split_whitespace().map(String::from).collect();

        if let Some(cmd) = args.first() {
            match cmd.as_str() {
                "exit" => {
                    if let Some(code_str) = args.get(1) {
                        match code_str.parse::<i32>() {
                            Ok(code) => Ok(Cmd::Exit(code)),
                            Err(_) => Err("Invalid exit code".into()),
                        }
                    } else {
                        Err("No exit code provided".into())
                    }
                }
                "echo" => {
                    if args.get(1).is_some() {
                        Ok(Cmd::Echo(args[1..].to_vec()))
                    } else {
                        Err("No exit code provided".into())
                    }
                }
                "type" => {
                    if let Some(cmd) = args.get(1) {
                        Ok(Cmd::Type(cmd.to_string()))
                    } else {
                        Err("No exit code provided".into())
                    }
                }
                "pwd" => Ok(Cmd::Pwd()),
                "cd" => {
                    if args.get(1).is_none() {
                        return Err("No exit code provided".into());
                    }

                    let mut original_dir = args.get(1).unwrap().to_string();
                    let nb_of_parent_dir = original_dir.matches("../").count();

                    if original_dir.starts_with("~") {
                        let home_path = env::var("HOME").unwrap();
                        original_dir = original_dir.replace("~", &home_path);
                    }

                    if nb_of_parent_dir == 0 {
                        return Ok(Cmd::Cd(original_dir));
                    }

                    let current_dir = current_dir();
                    let splited_current_dir: Vec<String> =
                        current_dir.split("/").map(String::from).collect();

                    let splited_original_dir: Vec<String> =
                        original_dir.split("/").map(String::from).collect();

                    let mut new_path = splited_current_dir
                        [..(splited_current_dir.len() - nb_of_parent_dir)]
                        .to_vec();
                    new_path.extend_from_slice(&splited_original_dir[(nb_of_parent_dir)..]);

                    Ok(Cmd::Cd(new_path.join("/")))
                }
                _ => {
                    if let Some(cmd) = args.first() {
                        Ok(Cmd::NotBuiltin(cmd.to_string(), args[1..].to_vec()))
                    } else {
                        Err("No exit code provided".into())
                    }
                }
            }
        } else {
            Err("Empty string!".into())
        }
    }
}

impl Cmd {
    pub fn execute(self) -> Result<(), Box<dyn Error>> {
        match self {
            Cmd::Exit(code) => {
                std::process::exit(code);
            }
            Cmd::Echo(items) => {
                for arg in items {
                    print!("{} ", arg);
                }

                println!();
                Ok(())
            }
            Cmd::Type(cmd) => {
                let builtins = Vec::from(["echo", "exit", "type", "pwd"]);

                if builtins.contains(&cmd.as_str()) {
                    println!("{} is a shell builtin", cmd);
                    return Ok(());
                }

                let exists = exist_in_path(&cmd);
                match exists {
                    Some(path) => {
                        println!(
                            "{} is {}",
                            &cmd,
                            Path::new(&path).join(&cmd).to_str().unwrap()
                        );
                        Ok(())
                    }
                    None => Err(format!("{}: not found", cmd).into()),
                }
            }
            Cmd::Pwd() => {
                let current_dir = env::current_dir().unwrap();
                println!("{}", current_dir.display());
                Ok(())
            }
            Cmd::Cd(dir) => {
                if !directory_exists(&dir) {
                    return Err(format!("{}: {}: No such file or directory", "cd", dir).into());
                }

                if let Err(msg) = env::set_current_dir(dir) {
                    return Err(Box::new(msg));
                }

                Ok(())
            }
            Cmd::NotBuiltin(cmd, args) => {
                let exists = exist_in_path(&cmd);
                let dir = match exists {
                    Some(p) => p,
                    None => {
                        return Err(format!("{}: not found", cmd).into());
                    }
                };

                let output = Command::new(cmd)
                    .args(args)
                    .current_dir(dir)
                    .output()
                    .expect("Failed to execute command");

                print!("{}", String::from_utf8(output.stdout).unwrap());
                Ok(())
            }
        }
    }
}

fn exist_in_path(cmd: &str) -> Option<String> {
    let path_env = env::var("PATH").unwrap();
    let path_dirs = path_env.split(":");

    for path in path_dirs {
        let p = Path::new(path).join(cmd);
        if p.exists() {
            return Some(path.to_string());
        }
    }

    None
}

fn directory_exists(path: &str) -> bool {
    let p = Path::new(path);
    p.exists()
}

fn current_dir() -> String {
    env::current_dir().unwrap().display().to_string()
}
