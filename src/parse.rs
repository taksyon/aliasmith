/// Parser library

pub struct Entry {
    timestamp: Option<u64>,
    duration: Option<u64>,
    command: String,
}

pub fn parse_history(bytes: &[u8]) -> Vec<Entry> {
    todo!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_empty_line() {
        let input = b"\n";
        let entries = parse_history(input);
    }
}
