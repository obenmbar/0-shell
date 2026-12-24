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
        }
    }
}
