use std::io::{self, Write};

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
                let line = input.trim();
                if line == "exit" {
                    break;
                }
                eprintln!("You typed: {}", line);
            }
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                break;
            }
        }
    }
}
