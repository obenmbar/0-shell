use std::io::{self, Write};
mod parser;
use parser::{ParseResult, parse_input};
fn main() {
    let mut buffer = String::new();

    loop {
        if buffer.is_empty() {
            print!("$ ");
        } else {
            print!("> ");
        }

        let _ = io::stdout().flush();

        match io::stdin().read_line(&mut buffer) {
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => match parse_input(&buffer) {
                ParseResult::Incomplete => continue,
                ParseResult::Empty => buffer.clear(),
                ParseResult::Complete(cmd, args) => {
                    buffer.clear();
                    if cmd == "exit" {
                        break;
                    } else {
                        println!("cmd: {:?} | args: {:?}", cmd, args);
                    }
                }
            },
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                break;
            }
        }
    }
}
