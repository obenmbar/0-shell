
use crate::builtins;


pub fn execute(cmd: &str, args: &[String],old_pwd:&mut  Option<String>) -> bool {
    match cmd {
        "exit" => return true,
        "cd" => builtins::cd(args,old_pwd),
        _ => eprintln!("Command '{}' not found", cmd),
    }
     false 
}
