use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args = env::args().skip(1).collect::<Vec<String>>();

    if args.is_empty() {
        eprintln!("rm: missing operand");
        std::process::exit(1);
    }

    let mut has_error = false;

    for path in args {
        let result = if Path::new(&path).is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };

        if let Err(error) = result {
            eprintln!("rm: cannot remove '{}': {}", path, error);
            has_error = true;
        }
    }

    if has_error {
        std::process::exit(1);
    }
}
