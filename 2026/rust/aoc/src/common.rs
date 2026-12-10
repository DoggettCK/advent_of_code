//! Input parsing helpers, ported from the 2025 Elixir `Test.Common`.
//!
//! File reading lives in `crate::input`; these work on the resulting string so
//! they can be used from a day's `part_one`/`part_two` or from its tests.

/// Non-empty lines of the input.
#[must_use]
pub fn lines(input: &str) -> Vec<&str> {
    input.lines().filter(|line| !line.is_empty()).collect()
}

/// Every integer on each non-empty line, one `Vec` per line.
pub fn ints(input: &str) -> Vec<Vec<i64>> {
    lines(input).into_iter().map(parse_ints).collect()
}

/// Every integer on the first non-empty line.
///
/// # Panics
///
/// If `input` has no non-empty lines, or an integer doesn't fit in `i64`.
#[must_use]
pub fn int_line(input: &str) -> Vec<i64> {
    let first = input
        .lines()
        .find(|line| !line.is_empty())
        .expect("input has no non-empty lines");

    parse_ints(first)
}

/// Every integer in `line`, in order, ignoring anything else. A `-` directly
/// before a digit makes it negative (same as the Elixir `~r/-?\d+/`), so
/// `"3-4"` parses as `[3, -4]`.
///
/// # Panics
///
/// If an integer doesn't fit in `i64`.
#[must_use]
pub fn parse_ints(line: &str) -> Vec<i64> {
    let bytes = line.as_bytes();
    let mut nums = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let start = i;
        if bytes[i] == b'-' {
            i += 1;
        }

        let digits_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }

        if i > digits_start {
            nums.push(
                line[start..i]
                    .parse()
                    .expect("integer out of range for i64"),
            );
        } else {
            i = start + 1;
        }
    }

    nums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_skips_empty_lines() {
        assert_eq!(lines("a\n\nb\r\nc\n"), vec!["a", "b", "c"]);
    }

    #[test]
    fn ints_per_line() {
        let input = "1 2 3\n\nx=-4, y=5\nno numbers";
        assert_eq!(ints(input), vec![vec![1, 2, 3], vec![-4, 5], vec![]]);
    }

    #[test]
    fn int_line_uses_first_non_empty_line() {
        assert_eq!(int_line("\n7,8,9\n10"), vec![7, 8, 9]);
    }

    #[test]
    fn parse_ints_handles_minus_signs() {
        assert_eq!(parse_ints("3-4"), vec![3, -4]);
        assert_eq!(parse_ints("--5 - 6"), vec![-5, 6]);
        assert_eq!(parse_ints("a-b"), Vec::<i64>::new());
    }
}
