//! Puzzle input loading. Inputs are read at runtime (not `include_str!`) so the
//! crate still compiles when the gitignored `real` inputs are missing.

use std::fs;
use std::path::PathBuf;

/// Loads `input/dayNN/example`, or `input/dayNN/example_<n>` when `n` is given.
pub fn example(day: u8, n: impl Into<Option<u8>>) -> String {
    match n.into() {
        Some(n) => read(day, &format!("example_{n}")),
        None => read(day, "example"),
    }
}

#[must_use]
pub fn real(day: u8) -> String {
    read(day, "real")
}

fn read(day: u8, kind: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("input")
        .join(format!("day{day:02}"))
        .join(kind);

    let contents = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("couldn't read {}: {err}", path.display()));

    // Only strip trailing newlines; leading/trailing spaces can be significant.
    let contents = contents.trim_end_matches(['\r', '\n']);
    assert!(
        !contents.is_empty(),
        "{} is empty, paste the puzzle input into it",
        path.display()
    );

    contents.to_string()
}
