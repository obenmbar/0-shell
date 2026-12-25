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


fn ls() {
    let entries = match fs::read_dir(".") {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("ls: {}", error);
            return;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) => {
                println!("{}", entry.file_name().to_string_lossy());
            }
            Err(error) => {
                eprintln!("ls: {}", error);
            }
        }
    }
}