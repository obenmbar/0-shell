use std::cmp::Ordering;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let args = env::args().skip(1).collect::<Vec<String>>();
    print!("{}", ls(&args));
}

fn strip_dot(name: &str) -> &str {
    name.trim_start_matches('.')
}

fn ls_cmp(left: &str, right: &str) -> Ordering {
    strip_dot(left)
        .to_lowercase()
        .cmp(&strip_dot(right).to_lowercase())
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

    let _ = (long_format, classify);

    for target in targets {
        let target_path = Path::new(target);

        if target_path.is_file() || target_path.is_symlink() {
            match fs::symlink_metadata(target_path) {
                Ok(_) => {
                    output.push_str(target);
                    output.push('\n');
                }
                Err(error) => {
                    eprintln!("ls: {}: {}", target, error);
                }
            }
            continue;
        }

        let entries = match fs::read_dir(target) {
            Ok(entries) => entries,
            Err(error) => {
                eprintln!("ls: {}: {}", target, error);
                continue;
            }
        };

        let mut collected_entries: Vec<(String, PathBuf, fs::Metadata)> = Vec::new();

        if show_all {
            for name in [".", ".."] {
                let path = target_path.join(name);
                match fs::symlink_metadata(&path) {
                    Ok(metadata) => collected_entries.push((name.to_string(), path, metadata)),
                    Err(error) => {
                        eprintln!("ls: {}: {}", target, error);
                    }
                }
            }
        }

        for entry in entries {
            match entry {
                Ok(entry) => {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if !show_all && name.starts_with('.') {
                        continue;
                    }

                    let path = entry.path();
                    match fs::symlink_metadata(&path) {
                        Ok(metadata) => collected_entries.push((name, path, metadata)),
                        Err(error) => {
                            eprintln!("ls: {}: {}", path.display(), error);
                        }
                    }
                }
                Err(error) => {
                    eprintln!("ls: {}: {}", target, error);
                }
            }
        }

        collected_entries.sort_by(|left, right| ls_cmp(&left.0, &right.0));

        for (name, _, _) in collected_entries {
            output.push_str(&name);
            output.push('\n');
        }
    }

    output
}
