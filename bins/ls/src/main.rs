use std::fs;

fn main() {
    let entries = fs::read_dir(".").unwrap();

    for entry in entries {
        let entry = entry.unwrap();

        println!("Name: {:?}", entry.file_name());
        println!("Path: {:?}", entry.path());

        println!("----------------");
    }
}


fn ls(args: &[String]) -> String {
    let mut output = String::new();
    let mut show_all = false;
    let mut long_format = false;
    let mut classify = false;
    let mut targets = Vec::new();

    for arg in args {
        if arg.starts_with('-') {
            for option in arg.chars().skip(1) {
                match option {
                    'a' => show_all = true,
                    'l' => long_format = true,
                    'F' => classify = true,
                    _ => {
                        eprintln!("ls: invalid option -- '{}'", option);
                        return output;
                    }
                }
            }
        } else {
            targets.push(arg.as_str());
        }
    }

    if targets.is_empty() {
        targets.push(".");
    }

    let _ = (show_all, long_format, classify);

    for target in targets {
        let entries = match fs::read_dir(target) {
            Ok(entries) => entries,
            Err(error) => {
                eprintln!("ls: {}: {}", target, error);
                continue;
            }
        };

        for entry in entries {
            match entry {
                Ok(entry) => {
                    output.push_str(&entry.file_name().to_string_lossy());
                    output.push('\n');
                }
                Err(error) => {
                    eprintln!("ls: {}: {}", target, error);
                }
            }
        }
    }

    output
}
