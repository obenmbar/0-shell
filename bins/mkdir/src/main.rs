fn main() {
    let args = std::env::args().skip(1).collect::<Vec<String>>();

    if args.is_empty() {
        eprintln!("mkdir: missing operand");
        std::process::exit(1);
    }
    let mut has_error = false;
    for dir in args.iter() {
        match std::fs::create_dir(dir) {
            Ok(()) => {}
            Err(e) => {
                eprintln!("mkdir: cannot create directory '{}': {}", dir, e);
                has_error = true;
            }
        }
    }

    if has_error {
        std::process::exit(1);
    }
}
