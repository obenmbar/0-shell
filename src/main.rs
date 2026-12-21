mod parser;
mod executor;
mod builtins;
use executor::execute;

use parser::{ParseResult, parse_input};
use std::io::{self, Write};
fn main() {
    let mut buffer = String::new();
      let mut old_pwd: Option<String> = None;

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
                    if execute(&cmd, &args,&mut old_pwd) {
                        break;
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
