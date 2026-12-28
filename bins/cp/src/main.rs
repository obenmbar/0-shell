use std::path::Path;
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<String>>();

    if args.is_empty() {
        eprintln!("cp: missing file operand");
        std::process::exit(1);
    }
    if args.len() == 1 {
        eprintln!("cp: missing destination file operand after '{}'", args[0]);
        std::process::exit(1);
    }

    let dest = Path::new(&args[args.len() - 1]);
    let sources = &args[..args.len() - 1];

    if sources.len() > 1 && !dest.is_dir() {
        eprintln!("cp: target '{}' is not a directory", dest.display());
        std::process::exit(1);
    }

    let mut has_error = false;
    for src in sources {
        let src_path = Path::new(src);

        if !src_path.exists() {
            eprintln!("cp: cannot stat '{}': No such file or directory", src);
            has_error = true;
            continue;
        }

        if src_path.is_dir() {
            eprintln!("cp: -r not specified; omitting directory '{}'", src);
            has_error = true;
            continue;
        }

        let target = if dest.is_dir() {
            match src_path.file_name() {
                Some(name) => dest.join(name),
                None => {
                    eprintln!("cp: invalid source file '{}'", src);
                    has_error = true;
                    continue;
                }
            }
        }else {
            dest.to_path_buf()
        };

    }
    if has_error {
        std::process::exit(1);
    }
}
