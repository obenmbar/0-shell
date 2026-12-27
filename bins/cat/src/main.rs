use std::env;
use std::io;

fn main() {
    let args = env::args().skip(1).collect::<Vec<String>>();
    let mut stdout = io::stdout().lock();

    if args.is_empty() {
        let mut stdin = io::stdin().lock();

        if let Err(e) = io::copy(&mut stdin, &mut stdout) {
            if e.kind() != io::ErrorKind::BrokenPipe {
                eprintln!("cat: {}", e);
                std::process::exit(1);
            }
            return;
        }
    }

    let mut has_error = false;

    for arg in args.iter() {
        if arg == "-" {
            let mut stdin = io::stdin().lock();
            if let Err(e) = io::copy(&mut stdin, &mut stdout) {
                if e.kind() != io::ErrorKind::BrokenPipe {
                    eprintln!("cat: {}", e);
                    has_error = true;
                }
            }
        } else {
            match std::fs::File::open(arg) {
                Ok(mut file) => {

                    if let Err(e) = io::copy(&mut file, &mut stdout) {
                        if e.kind() != io::ErrorKind::BrokenPipe {
                             eprintln!("cat: {}: {}", arg, e);
                            has_error = true;
                        }
                    }

                }
                Err(e) => {
                    eprintln!("cat: {}: {}", arg, e);
                    has_error = true;
                }
            }
        }
    }

      if has_error {
        std::process::exit(1);
      }
      
}
