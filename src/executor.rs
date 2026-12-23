
use crate::builtins;
use std::env;
use std::path::Path;
use std::process::Command;
pub fn execute(cmd: &str, args: &[String], old_pwd: &mut Option<String>) -> bool {
    match cmd {
        "exit" => return true,
        "cd" => builtins::cd(args, old_pwd),
        _ => {
            let path =  match env::current_exe() {
                 Ok(exe) => match exe.parent() {
                    Some(dir) => dir.join(cmd),
                    None  =>  {
                                  eprintln!("Command '{}' not found", cmd);
                                   return false;
                    }
                 } ,
                 Err(_) => {
                     eprintln!("Command '{}' not found", cmd);
                     return false;
                 },
            };
            
            if Path::new(&path).exists() {
                 match Command::new(&path).args(args).status() {
                    Ok(__) => {},
                    Err(e) => eprintln!("Error executing '{}': {}", cmd, e),
                 }
            } else {
               eprintln!("Command '{}' not found", cmd);
            }   
        },
    }
    false
}
