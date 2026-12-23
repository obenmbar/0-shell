use std::env;

pub fn cd(args: &[String], old_pwd: &mut Option<String>) {
    if args.len() > 1 {
        eprintln!("cd: too many arguments");
        return;
    }
    let mut print_path = false;

    let target = match args.first().map(|s| s.as_str()) {
        None | Some("~") => match env::var("HOME") {
            Ok(home) => home,
            Err(_) => {
                eprintln!("cd: HOME not set");
                return;
            }
        },
        Some("-") => {
            print_path = true;
            match old_pwd {
                Some(prev) => prev.clone(),
                None => {
                    eprintln!("cd: OLDPWD not set");
                    return;
                }
            }
        }
        Some(path) if path.starts_with("~/") => match env::var("HOME") {
            Ok(home) => format!("{}{}", home, &path[1..]),
            Err(_) => {
                eprintln!("cd: HOME not set");
                return;
            }
        },
        Some(path) => path.to_string(),
    };

        let  current =  env::current_dir()
        .ok().
        map(|p| p.to_string_lossy().into_owned());

    if let Err(e) = env::set_current_dir(&target) {
        eprintln!("cd: {}: {}", target, e);
        return;
    }

    
     *old_pwd = current;
     
    if print_path {
        println!("{}", target)
    }
}
