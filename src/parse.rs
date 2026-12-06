//! Parser library
#[derive(PartialEq, Debug)]
pub struct Entry {
    timestamp: Option<u64>,
    duration: Option<u64>,
    command: String,
}

#[allow(unused_variables)]
pub fn parse_history(bytes: &[u8]) -> Vec<Entry> {
    let iter = bytes.split(|&b| b == b'\n');
    todo!();
}

// tests
// ―――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn skips_empty_line() {
        let input: &[u8] = b"\n";
        let entries: Vec<Entry> = parse_history(input); // should be an empty vector

        assert_eq!(entries, vec![]);
    }

    #[test]
    fn parses_extended_line() {
        let input: &[u8] = b": 1700000000:0;git status\n";
        let entries: Vec<Entry> = parse_history(input);

        assert_eq!(
            entries,
            vec![Entry {
                timestamp: Some(1700000000),
                duration: Some(0),
                command: String::from("git status")
            }]
        );
    }

    /// For when there are multiline commands joined by a backslash
    #[test]
    fn joins_multiline_command() {
        let input: &[u8] = b": 1700000000:0;echo one\\\ntwo\n"; // double backslash means one backslash
        let entries: Vec<Entry> = parse_history(input);

        assert_eq!(
            entries,
            vec![Entry {
                timestamp: Some(1700000000),
                duration: Some(0),
                command: String::from("echo one\ntwo") // keep \n, loops use them
            }]
        );
    }

    #[test]
    fn parses_no_timestamp() {
        let input: &[u8] = b"ls -la\n";
        let entries: Vec<Entry> = parse_history(input);

        assert_eq!(
            entries,
            vec![Entry {
                timestamp: None,
                duration: None,
                command: String::from("ls -la")
            }]
        );
    }

    #[test]
    fn parses_two_lines() {
        let input: &[u8] = b": 1700000000:0;cat file.txt\n: 1700000023:0;git push\n";
        let entries: Vec<Entry> = parse_history(input);

        assert_eq!(
            entries,
            vec![
                Entry {
                    timestamp: Some(1700000000),
                    duration: Some(0),
                    command: String::from("cat file.txt")
                },
                Entry {
                    timestamp: Some(1700000023),
                    duration: Some(0),
                    command: String::from("git push")
                }
            ]
        )
    }
}
