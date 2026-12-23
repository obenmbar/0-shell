
use crate::builtins;
use std::path::Path;

pub fn execute(cmd: &str, args: &[String], old_pwd: &mut Option<String>) -> bool {
    match cmd {
        "exit" => return true,
        "cd" => builtins::cd(args, old_pwd),
        _ => {
            let path =  format!("target/debug/{}",cmd);
            if Path::new(&path).exists() {
                println!("Found: {}", path);
            } else {
               eprintln!("Command '{}' not found", cmd);
            }   
        },
    }
    false
}
