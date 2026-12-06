# Shell-History Alias Miner: Project Plan

A Rust CLI (command-line interface) that reads your shell history, finds commands you repeat, and suggests aliases that save the most keystrokes.

Working name: TBD (candidates: `assay`, `nick`, `trodden`, `aliasmine`). Check crates.io and the Nix package list before committing to one.

---

## 1. The pipeline

```
history file -> parse -> normalize -> mine -> score -> suggest names -> output
```

| Stage | What it does |
|-------|--------------|
| **Read** | Find `~/.zsh_history` (or the `HISTFILE` variable). Read it as raw bytes, not a `String`. |
| **Parse** | Turn each line into an `Entry { timestamp, duration, command }`. Zsh extended format looks like `: 1700000000:0;git status`. A command that continues onto the next line ends with a backslash, so those lines must be joined. |
| **Normalize** | Split each command into tokens (`shlex` crate). Keep the program and flags; replace paths, numbers, and quoted strings with placeholders. `git commit -m "fix typo"` becomes the template `git commit -m <str>`. |
| **Mine** | Count exact commands, templates, and n-grams (runs of n consecutive commands, such as `git add .` then `git commit`). |
| **Score** | keystrokes saved = `count * (command length - alias length)`. Add a recency weight later. |
| **Suggest names** | Build a candidate from initials (`git status` -> `gs`). Check it against existing aliases and every program on `PATH` so it never shadows something real. |
| **Output** | Print a table by default. `--emit zsh` prints ready-to-paste `alias` lines. |

### Core data types (sketch)

```rust
struct Entry {
    timestamp: Option<u64>,
    duration: Option<u64>,
    command: String,
}

struct Candidate {
    template: String,
    count: usize,
    keystrokes_saved: usize,
    suggested_name: String,
}
```

---

## 2. Project layout

One crate with a library and a thin binary, so the logic is easy to test.

```
src/
  main.rs        # parses args, calls the library
  lib.rs
  parse.rs       # stage: parse
  normalize.rs   # stage: normalize
  mine.rs        # stages: mine + score
  suggest.rs     # stage: suggest names
  report.rs      # stage: output
tests/
  fixtures/      # small hand-written history files
```

---

## 3. Milestones

Each milestone is small and ends with a passing test.

| # | Goal | Rust skills practiced |
|---|------|------|
| 0 | `cargo new`, add `clap` (derive), print `--help` | crates, derive macros |
| 1 | Parse a history file into `Vec<Entry>` | `&[u8]`, `Result`, the `?` operator |
| 2 | Count exact commands, show the top 20 | `HashMap` and its `entry` API, sorting |
| 3 | Normalize into templates | iterators, `shlex`, enums |
| 4 | Scoring and n-grams | `windows()`, closures |
| 5 | Name suggestions with collision checks | scanning `PATH`, `HashSet` |
| 6 | `--emit zsh`, `--min-count`, `--ignore` | `clap` options, the `Display` trait |
| 7 | Config file, tests, packaging | `serde` with TOML (Tom's Obvious Minimal Language) |

Packaging idea for milestone 7: build it with `buildRustPackage` in the Nix flake.

---

## 4. Crates

- `clap`: argument parsing
- `anyhow`: easy error handling
- `shlex`: splitting commands into tokens
- `directories`: finding standard config and home paths
- `comfy-table`: the output table
- `serde` and `toml`: config file
- Testing: `insta` (snapshot tests), `assert_cmd` (runs the binary in tests), `tempfile`

---

## 5. Gotchas to know early

- **Zsh escapes some bytes.** It stores special and non-ASCII characters with a marker byte (`0x83`) followed by a modified byte. Reading the file as a `String` can fail with invalid-UTF-8 (Unicode Transformation Format, 8-bit) errors. Read bytes first, decode afterward.
- **Multi-line commands.** Write a test for backslash-joining before the parser.
- **Privacy.** History often contains tokens and passwords typed into commands. Never print raw commands by default, consider a `--redact` option, and never send history anywhere.
- **Test with fake data.** Use hand-written fixtures, not your real history.
- **Shared history.** Zsh can write duplicate or interleaved entries across terminals; decide early how to treat duplicates.

---

## 6. Suggested first session

1. Do milestones 0 and 1 together.
2. Write the failing tests for the parser first (plain line, extended-format line, multi-line command, non-ASCII bytes).
3. Make them pass.

Getting a green test early is very motivating.

---

## 7. Later ideas

- Bash and fish history support
- Recency weighting and time-window filters
- Pipe-aware mining (`cmd1 | cmd2` as one unit)
- Suggest shell functions, not just aliases, for templates with placeholders
- A TUI (terminal user interface) for accepting or rejecting suggestions
