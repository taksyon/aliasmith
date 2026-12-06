/// Parser library
#[derive(PartialEq, Debug)]
pub struct Entry {
    timestamp: Option<u64>,
    duration: Option<u64>,
    command: String,
}

pub fn parse_history(bytes: &[u8]) -> Vec<Entry> {
    todo!();
}

// tests
// ―――――――――――――――――――――――――――――――――――――――――――――――――――――――――
#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;

    #[test]
    fn parses_empty_line() {
        let input: &[u8; 1] = b"\n";
        let entries: Vec<Entry> = parse_history(input);

        assert_eq!(
            entries,
            vec![Entry {
                timestamp: None,
                duration: None,
                command: String::from(""),
            }]
        );
    }

    #[test]
    fn parses_extended_line() {
        let input: &[u8; 26] = b": 1700000000:0;git status\n";
        let entries: Vec<Entry> = parse_history(input);

        assert_eq!(
            entries,
            vec![Entry {
                timestamp: Some(1700000000),
                duration: Some(0),
                command: String::from("git status"),
            }]
        );
    }

    /// For when there are multiline commands joined by a backslash
    #[test]
    fn joins_multiline_command() {
        let input = b": 1700000000:0;echo one\\\ntwo\n"; // double backslash means one backslash
        let entries = parse_history(input);

        assert_eq!(
            entries,
            vec![Entry {
                timestamp: Some(1700000000),
                duration: Some(0),
                command: String::from("echo one two"), // we don't care if it's multiline
            }]
        );
    }
}
