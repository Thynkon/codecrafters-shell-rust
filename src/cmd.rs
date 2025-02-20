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

static BUILTINS: [&str; 5] = ["echo", "exit", "type", "pwd", "cd"];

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

fn handle_single_quotes(cmd_args: String) -> Option<Vec<String>> {
    let mut chars = cmd_args.chars().peekable();
    let mut parsed_args: Vec<String> = vec![];
    let mut buffer = String::new();
    let mut last_quotation = false;
    let mut nb_quotation_marks = 0;

    while let Some(c) = chars.next() {
        if last_quotation {
            nb_quotation_marks -= 1;
            last_quotation = false;
        }

        if c == '\'' {
            nb_quotation_marks += 1;
            if let Some(next_c) = chars.peek() {
                if *next_c == '\'' {
                    nb_quotation_marks -= 1;
                    last_quotation = true;
                    continue;
                }
            } else if nb_quotation_marks == 2 {
                parsed_args.push(buffer.clone());
                buffer.clear();
                nb_quotation_marks = 0;
            }
            continue;
        }

        if nb_quotation_marks < 2 {
            buffer.push(c);
        } else if !buffer.is_empty() {
            parsed_args.push(buffer.clone());
            buffer.clear();
            last_quotation = false;
            nb_quotation_marks = 0;
        }
    }

    Some(parsed_args)
}

impl TryFrom<String> for Cmd {
    type Error = Box<dyn Error>;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let args: Vec<String> = s.split_whitespace().map(String::from).collect();
        let single_args_cmds = ["pwd"];
        let cmd = args.first().unwrap();

        // TODO: check length

        if BUILTINS.contains(&cmd.as_str()) {
            if single_args_cmds.contains(&cmd.as_str()) && cmd.as_str() == "pwd" {
                return Ok(Cmd::Pwd());
            }

            if args.get(1).is_none() {
                return Err("Missing arguments".into());
            }
        }

        let nb_of_quotation_marks = s.matches("'").count();
        let cmd_args = s
            .replace(args.first().unwrap(), "")
            .trim_start()
            .to_string();

        let mut parsed_args: Vec<String> = vec![];
        if nb_of_quotation_marks != 0 && nb_of_quotation_marks % 2 == 0 {
            parsed_args = handle_single_quotes(cmd_args).unwrap();
        } else {
            parsed_args = args[1..].to_vec();
        }

        match cmd.as_str() {
            "exit" => match args.get(1).unwrap().parse::<i32>() {
                Ok(code) => Ok(Cmd::Exit(code)),
                Err(_) => Err("Invalid exit code".into()),
            },
            "echo" => Ok(Cmd::Echo(parsed_args)),
            "type" => Ok(Cmd::Type(args.get(1).unwrap().to_string())),
            "cd" => {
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

                let mut new_path =
                    splited_current_dir[..(splited_current_dir.len() - nb_of_parent_dir)].to_vec();
                new_path.extend_from_slice(&splited_original_dir[(nb_of_parent_dir)..]);

                Ok(Cmd::Cd(new_path.join("/")))
            }
            _ => Ok(Cmd::NotBuiltin(cmd.to_string(), parsed_args)),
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
                if BUILTINS.contains(&cmd.as_str()) {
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
