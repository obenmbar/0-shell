pub enum ParseResult {
    Complete(String, Vec<String>),
    Empty,
    Incomplete,
}

pub fn parse_input(input: &str) -> ParseResult {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;

    for ch in input.trim().chars() {
        if ch == '\'' && !in_double {
            in_single = !in_single;
        } else if ch == '"' && !in_single {
            in_double = !in_double;
        } else if ch.is_whitespace() && !in_double && !in_single {
            if !current.is_empty() {
                args.push(current.clone());
                current.clear();
            }
        } else {
            current.push(ch)
        }
    }

    if in_single || in_double {
        return ParseResult::Incomplete;
    }

    if !current.is_empty() {
        args.push(current);
    }

    if args.is_empty() {
        return ParseResult::Empty;
    }

    let cmd = args.remove(0);

    ParseResult::Complete(cmd, args)
}
