use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args = env::args().skip(1).collect::<Vec<String>>();

    if args.len() < 2 {
        eprintln!("mv: missing operand");
        std::process::exit(1);
    }

    let destination = Path::new(&args[args.len() - 1]);
    let sources = &args[..args.len() - 1];
    let destination_is_dir = destination.is_dir();

    if sources.len() > 1 && !destination_is_dir {
        eprintln!("mv: target '{}' is not a directory", destination.display());
        std::process::exit(1);
    }

    let mut has_error = false;

    for source in sources {
        let target = if destination_is_dir {
            match Path::new(source).file_name() {
                Some(name) => destination.join(name),
                None => {
                    eprintln!("mv: cannot move '{}'", source);
                    has_error = true;
                    continue;
                }
            }
        } else {
            destination.to_path_buf()
        };

        if let Err(error) = fs::rename(source, &target) {
            eprintln!(
                "mv: cannot move '{}' to '{}': {}",
                source,
                target.display(),
                error
            );
            has_error = true;
        }
    }

    if has_error {
        std::process::exit(1);
    }
}
