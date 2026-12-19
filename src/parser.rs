
pub fn parse_input(input: &str) -> Option<(&str, Vec<&str>)> {
    let line = input.trim();
    if line.is_empty() {
        return None;
    }

    let mut parts = line.split_whitespace();
    let cmd: &str = parts.next()?;
    let args: Vec<&str> = parts.collect();
    
    Some((cmd,args))
}
