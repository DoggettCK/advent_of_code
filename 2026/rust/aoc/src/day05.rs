//! <https://adventofcode.com/2026/day/5>

use std::collections::HashSet;

/// Four-digit display limit
const MAX_VALUE: u64 = 9999;

enum Button {
    Append { a: u64 },
    Multiply { a: u64 },
    Divide { a: u64 },
    Convert { a: u64, b: u64 },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, n: u64) -> u64 {
        match *self {
            Button::Append { a } => n * 10 + a,
            Button::Multiply { a } => n * a,
            Button::Divide { a } => n / a,
            Button::Convert { a, b } => n
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{n:o}").parse().unwrap(),
            Button::Backspace => n / 10,
        }
    }
}

impl std::str::FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let body = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("bad button: {s}"))?;

        let num = |t: &str| t.parse().map_err(|_| format!("bad number in {s}"));

        Ok(match body {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ if let Some(a) = body.strip_prefix('*') => Button::Multiply { a: num(a)? },
            _ if let Some(a) = body.strip_prefix('/') => Button::Divide { a: num(a)? },
            _ if let Some((a, b)) = body.split_once("->") => Button::Convert {
                a: num(a)?,
                b: num(b)?,
            },
            _ => Button::Append { a: num(body)? },
        })
    }
}

/// Sums every reachable number from 0 by pressing at most `max_presses` buttons. `usize::MAX` for
/// `max_presses` means no limit.
///
/// This is a BFS. Each round expands only the numbers first seen in the previous round. It stops
/// when the press limit is hit, or when a round finds nothing new. A press whose result would go
/// over `MAX_VALUE` does nothing, so those results are dropped. That cap also guarantees the search
/// eventually ends.
fn reachable_sum(buttons: &[Button], max_presses: usize) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..max_presses {
        if frontier.is_empty() {
            break;
        }

        frontier = frontier
            .iter()
            .flat_map(|&n| buttons.iter().map(move |b| b.apply(n)))
            .filter(|&n| n <= MAX_VALUE) // drop if button press will make output too big
            .filter(|&n| seen.insert(n)) // only keep newly-seen numbers
            .collect();
    }

    seen.into_iter().sum()
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|t| t.parse().unwrap())
        .collect()
}

#[must_use]
pub fn part_one(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    reachable_sum(&buttons, 3)
}

#[must_use]
pub fn part_two(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    reachable_sum(&buttons, usize::MAX)
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 5;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 4_268);
        assert_eq!(super::part_one(&real(DAY)), 23_972);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 35_332_647);
        assert_eq!(super::part_two(&real(DAY)), 41_361_389);
    }
}
