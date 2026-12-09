//! Parser library
//! Implementing bash/zsh first, then other shells

/*―――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――*/
#[derive(PartialEq, Debug)]
pub struct Entry {
    command:   String,
    timestamp: Option<u64>,
    duration:  Option<u64>,
    // paths:     Option<String>, // fish
}


impl Entry {
    fn new(
        timestamp: Option<u64>,
        duration: Option<u64>,
        command: String,
    ) -> Self {
        Entry {
            command:   command,
            timestamp: timestamp,
            duration:  duration,
        }
    }
}
/*―――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――*/
/*
pub enum HistoryFile {
    Bash,
    BashHistTIme,
    Zsh,
    ZshExt,
}
 */

/*―――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――*/
/// Parse `$HISTFILE` or other history file given a path
/// (TODO: make arg for path)
///
/// #### Parameters:
/// - bytes: array of bytes (one line of history)
/// #### Returns
/// - A vector of entries
/// ---
/// <br>
///
/// | Column1  | Column2  |
/// | ------   | -------  |
/// | Item1    | Item2    |


pub fn parse_history(bytes: &[u8]) -> Vec<Entry> {
    let mut lines = bytes.split(|&b| b == b'\n');

    let mut entries: Vec<Entry> = vec![];

    while let Some(line) = lines.next() {
        // determine shell type + format

        // zsh extended format:
        // `: timestamp:duration;command`
        if let Some(stripped) = line.strip_prefix(b": ") {
            let mut halves = stripped.splitn(2, |&b| b == b':');

            let timestamp = parse_u64(halves.next().unwrap());
            let Some(remains) = halves.next()
            else {
                continue;
            };

            let mut halves = remains.splitn(2, |&b| b == b';');

            let duration = parse_u64(halves.next().unwrap());
            let command = {
                String::from(
                    str::from_utf8(halves.next().unwrap())
                        .ok()
                        .unwrap(),
                );
            };

            entries.push(Entry::new(timestamp, duration, command));
        }
        // bash HISTTIME FORMAT
        else if let Some(stripped) = line.strip_prefix(b"#") {
            if line.starts_with(b"+") {
                eprintln!("tcsh not supported yet");
            }
        };
    }


    todo!();
}

/*―――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――*/
/// parse_u64()
/// parse text as a number
pub fn parse_u64(bytes: &[u8]) -> Option<u64> {
    std::str::from_utf8(bytes)
        .ok()?
        .parse()
        .ok()
}


/*―――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――*/
// tests
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn skips_empty_line() {
        let input = b"\n";
        let entries = parse_history(input); // should be an empty vector

        assert_eq!(entries, vec![]);
    }

    #[test]
    fn parses_extended_line() {
        let input = b": 1700000000:0;git status\n";
        let entries = parse_history(input);

        assert_eq!(
            entries,
            vec![
                // Entry::new(Some(1700000000), Some(0), String::from("git status")),
                Entry {
                    timestamp: Some(1700000000),
                    duration:  Some(0),
                    command:   String::from("git status"),
                }
            ]
        );
    }

    /// For when there are multiline commands joined by a backslash
    #[test]
    fn joins_multiline_command() {
        let input: &[u8] = b": 1700000000:0;echo one\\\ntwo\n";
        let entries = parse_history(input);

        assert_eq!(
            entries,
            vec![Entry {
                timestamp: Some(1700000000),
                duration:  Some(0),
                command:   String::from("echo one\ntwo"),
            }]
        );
    }

    #[test]
    fn parses_no_timestamp() {
        let input: &[u8] = b"ls -la\n";
        let entries = parse_history(input);

        assert_eq!(
            entries,
            vec![Entry {
                timestamp: None,
                duration:  None,
                command:   String::from("ls -la"),
            }]
        );
    }

    #[test]
    fn parses_two_lines() {
        let input: &[u8] =
            b": 1700000000:0;cat file.txt\n: 1700000023:0;git push\n";
        let entries = parse_history(input);

        assert_eq!(
            entries,
            vec![
                Entry {
                    timestamp: Some(1700000000),
                    duration:  Some(0),
                    command:   String::from("cat file.txt"),
                },
                Entry {
                    timestamp: Some(1700000023),
                    duration:  Some(0),
                    command:   String::from("git push"),
                }
            ]
        )
    }
}
