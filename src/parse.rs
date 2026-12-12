//! Parser library
//! Implementing bash/zsh first, then other shells

use std::process::Command; // gonna need this to run shell commands
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::DateTime;

use crate::parse;

/// 1990-01-01 00:00:00 UTC: predates any shell that writes timestamped history.
/// Generated with: `date -u -d 1990-01-01 +%s`
const MIN_TIMESTAMP: u64 = 631_152_000;

/// weight recent commands from timestamp more heavily maybe? (graph? idk)
#[derive(PartialEq, Debug)]
pub struct Entry {
    command:   String,
    timestamp: Option<u64>,
    duration:  Option<u64>,
    // paths:     Option<String>,        // e.g."~/.zsh_history"
    // format:    Option<HistoryFormat>, // e.g. ZshExt, BashHistTime
}


impl Entry {
    fn new(
        command: String,
        timestamp: Option<u64>,
        duration: Option<u64>,
    ) -> Self {
        Entry {
            command:   command,
            timestamp: timestamp,
            duration:  duration,
        }
    }
}

// ―――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――
/// _Parse `$HISTFILE` or other history file given a path_
/// ##### Parameters:
/// - bytes: array of bytes (one line of history)
/// ##### Returns:
/// - A vector of entries
pub fn parse_history(bytes: &[u8]) -> Vec<Entry> {
    let mut lines = bytes.split(|&b| b == b'\n');

    let mut entries: Vec<Entry> = vec![];

    // possible lines:
    // zsh, tcsh, bash timestamp, plain command
    while let Some(line) = lines.next() {
        if let Some(zsh_ext_entry) = parse_zsh(line) {
            entries.push(zsh_ext_entry);
        } else if let Some(tcsh_entry) = parse_tcsh(line, lines.next()) {
            entries.push(tcsh_entry);
        } else if let Some(bash_entry) = parse_bash(line, lines.next()) {
            entries.push(bash_entry)
        };
        // entry starts with `#`? comment?
    }
    todo!();
}
// ―――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――――


/// convert bytes to text then parse as a 64-bit number
pub fn parse_u64(bytes: &[u8]) -> Option<u64> {
    std::str::from_utf8(bytes)
        .ok()?
        .parse()
        .ok()
}


// could be multiline
pub fn parse_command(bytes: &[u8]) -> Option<String> {
    todo!();
}


fn unmetafy() -> () {
    todo!();
}


fn valid_timestamp(ts_64: u64, cur_time: SystemTime) -> Option<u64> {
    let ts_time: SystemTime =
        UNIX_EPOCH.checked_add(Duration::from_secs(ts_64))?;


    if ts_64 < MIN_TIMESTAMP {
        return None;
    } else if ts_time > cur_time.checked_add(Duration::from_hours(24))? {
        todo!(); // recency weighting
    } else {
        return None;
    }
}


/// _zsh extended format:_ `": timestamp:duration;command"`
fn parse_zsh(line: &[u8]) -> Option<Entry> {
    let rest = line.strip_prefix(b": ")?;
    let (ts, rest) = split_once(rest, b':')?;
    let (dur, cmd) = split_once(rest, b';')?;

    // zsh handles interactive comments if the user ran
    // `setopt interactive comments`, handle that

    Some(Entry::new(
        String::from_utf8_lossy(cmd).into_owned(), // for corrupt bytes
        parse_u64(ts),
        parse_u64(dur),
    ))
}

/// bash extended via HISTTIME
fn parse_bash(line: &[u8], next: Option<&[u8]>) -> Option<Entry> {
    let rest = line.strip_prefix(b"#")?;
    if let Some(ts) = parse_u64(rest) { // then it is a timestamp
    } else { // it is multiline command
        // bash allows interactive comments
        // so if it starts with hash and isnt a number,
        // it is a comment
    }


    todo!();
}


/// tcsh extended
fn parse_tcsh(line: &[u8], next: Option<&[u8]>) -> Option<Entry> {
    let line = line.strip_prefix(b"#+")?;
    parse_bash(line, next)
}


/// Split a byte slice at the first occurrence of `delim`.
fn split_once(s: &[u8], delim: u8) -> Option<(&[u8], &[u8])> {
    let i = s
        .iter()
        .position(|&b| b == delim)?;
    Some((&s[..i], &s[i + 1..]))
}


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
                    command:   String::from("git status"),
                    timestamp: Some(1_700_000_000),
                    duration:  Some(0),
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
                command:   String::from("echo one\ntwo"),
                timestamp: Some(1_700_000_000),
                duration:  Some(0),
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
                command:   String::from("ls -la"),
                timestamp: None,
                duration:  None,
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
                    command:   String::from("cat file.txt"),
                    timestamp: Some(1700000000),
                    duration:  Some(0),
                },
                Entry {
                    command:   String::from("git push"),
                    timestamp: Some(1700000023),
                    duration:  Some(0),
                }
            ]
        )
    }
}
