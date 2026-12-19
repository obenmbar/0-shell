use std::io::{self, Write};
mod parser;
use parser::parse_input;
fn main() {
    loop {
        print!("$ ");

        let _ =  io::stdout().flush();

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(0) => {
               println!();
                break;
            }
            Ok(_) => {
                 if let Some((cmd,args)) =  parse_input(&input) {
                     if cmd == "exit" {
                        break;
                     }
                       println!("Command: {} | Args: {:?}", cmd, args);
                 }
            }
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                break;
            }
        }
    }
}
