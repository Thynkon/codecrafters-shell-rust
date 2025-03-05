use crate::os;

use std::env;
use std::error::Error;
use std::path::Path;
use std::process::Command;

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

enum Quote {
    Single,
    Double,
}

struct QuoteChar {
    typ: Quote,
    value: char,
}

impl QuoteChar {
    pub fn is_quote(c: char) -> bool {
        c == '\'' || c == '"'
    }

    pub fn get_type(c: char) -> Option<Quote> {
        if !QuoteChar::is_quote(c) {
            return None;
        }

        if c == '\'' {
            Some(Quote::Single)
        } else {
            Some(Quote::Double)
        }
    }

    pub fn handle(self, cmd_args: String) -> Result<Vec<String>, Box<dyn Error>> {
        let mut chars = cmd_args.chars().peekable();
        let mut parsed_args: Vec<String> = vec![];
        let mut buffer = String::new();
        let mut last_quotation = false;
        let mut nb_quotation_marks: u32 = 0;

        while let Some(c) = chars.next() {
            if last_quotation {
                nb_quotation_marks -= 1;
                last_quotation = false;
            }

            if c == self.value {
                nb_quotation_marks += 1;
                if let Some(next_c) = chars.peek() {
                    if *next_c == self.value {
                        nb_quotation_marks -= 1;
                        last_quotation = true;
                        continue;
                    }
                } else if nb_quotation_marks == 2 {
                    // nothing left and end of string with quotes
                    parsed_args.push(buffer.clone());
                    buffer.clear();
                    nb_quotation_marks = 0;
                }
                continue;
            }

            if nb_quotation_marks == 1 {
                buffer.push(c);
            } else if !buffer.is_empty() {
                parsed_args.push(buffer.clone());
                buffer.clear();
                last_quotation = false;
                nb_quotation_marks = 0;
            }
        }

        Ok(parsed_args)
    }
}

struct TokenParser {
    line: String,
    tokens: Vec<String>,
    cmd: String,
}

impl TokenParser {
    pub fn parse(line: String) -> Result<Self, Box<dyn Error>> {
        let mut tokens: Vec<String> = {
            let this = &line;
            this.trim_start_matches(|c: char| c.is_whitespace())
        }
        .split_whitespace()
        .map(String::from)
        .collect();
        let nb_of_quotation_marks = line.matches("'").count();
        let nb_of_double_quotation_marks = line.matches("\"").count();
        let cmd_args = line
            .replace(tokens.first().unwrap(), "")
            .trim_start()
            .to_string();
        let cmd = tokens.first().unwrap().to_string();

        if nb_of_quotation_marks != 0 && nb_of_quotation_marks % 2 == 0 {
            let q_char = QuoteChar {
                typ: Quote::Single,
                value: '\'',
            };
            tokens = q_char.handle(cmd_args)?;
        } else if nb_of_double_quotation_marks != 0 && nb_of_double_quotation_marks % 2 == 0 {
            let q_char = QuoteChar {
                typ: Quote::Double,
                value: '"',
            };
            tokens = q_char.handle(cmd_args)?;
        } else {
            tokens = tokens[1..].to_vec();
        }

        Ok(TokenParser { line, tokens, cmd })
    }
}

impl TryFrom<String> for Cmd {
    type Error = Box<dyn Error>;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let parser = TokenParser::parse(s)?;
        let single_args_cmds = ["pwd"];

        if BUILTINS.contains(&parser.cmd.as_str()) {
            if single_args_cmds.contains(&parser.cmd.as_str()) && parser.cmd.as_str() == "pwd" {
                return Ok(Cmd::Pwd());
            }

            if parser.tokens.is_empty() {
                return Err("Missing arguments".into());
            }
        }

        match parser.cmd.as_str() {
            "exit" => match parser.tokens.first().unwrap().parse::<i32>() {
                Ok(code) => Ok(Cmd::Exit(code)),
                Err(_) => Err("Invalid exit code".into()),
            },
            "echo" => Ok(Cmd::Echo(parser.tokens)),
            "type" => Ok(Cmd::Type(parser.tokens.first().unwrap().to_string())),
            "cd" => {
                let mut original_dir = parser.tokens.first().unwrap().to_string();
                let nb_of_parent_dir = original_dir.matches("../").count();

                if original_dir.starts_with("~") {
                    let home_path = env::var("HOME").unwrap();
                    original_dir = original_dir.replace("~", &home_path);
                }

                if nb_of_parent_dir == 0 {
                    return Ok(Cmd::Cd(original_dir));
                }

                let current_dir = os::current_dir();
                let splited_current_dir: Vec<String> =
                    current_dir.split("/").map(String::from).collect();

                let splited_original_dir: Vec<String> =
                    original_dir.split("/").map(String::from).collect();

                let mut new_path =
                    splited_current_dir[..(splited_current_dir.len() - nb_of_parent_dir)].to_vec();
                new_path.extend_from_slice(&splited_original_dir[(nb_of_parent_dir)..]);

                Ok(Cmd::Cd(new_path.join("/")))
            }
            _ => Ok(Cmd::NotBuiltin(parser.cmd.to_string(), parser.tokens)),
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

                let exists = os::exist_in_path(&cmd);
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
                if !os::directory_exists(&dir) {
                    return Err(format!("{}: {}: No such file or directory", "cd", dir).into());
                }

                if let Err(msg) = env::set_current_dir(dir) {
                    return Err(Box::new(msg));
                }

                Ok(())
            }
            Cmd::NotBuiltin(cmd, args) => {
                let exists = os::exist_in_path(&cmd);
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
