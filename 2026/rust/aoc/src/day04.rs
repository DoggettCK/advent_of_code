//! https://adventofcode.com/2026/day/4

use crate::common::lines;

pub fn part_one(input: &str) -> usize {
    lines(input)
        .into_iter()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| min_period(line.as_bytes()))
        .sum()
}

pub fn part_two(input: &str) -> u64 {
    let bytes: Vec<u8> = input
        .as_bytes()
        .iter()
        .copied()
        .filter(|&b| match b {
            b'?' | b'v' | b'r' | b'g' | b'b' | b'o' | b'y' => true,
            _ => false,
        })
        .collect();

    min_period(&bytes) as u64
}

fn period_works(s: &[u8], period: usize) -> bool {
    let mut slots = vec![None; period];

    for (i, &b) in s.iter().enumerate() {
        if b == b'?' {
            continue;
        }

        let slot = i % period;

        match slots[slot] {
            None => slots[slot] = Some(b),
            Some(prev) if prev != b => return false,
            _ => {}
        }
    }

    true
}

fn min_period(s: &[u8]) -> usize {
    let n = s.len();
    for period in 1..=n {
        if period_works(s, period) {
            return period;
        }
    }

    // period == n always works, so we should never reach here
    s.len()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 4;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one("rgbrgbrgb"), 3);
        assert_eq!(super::part_one("?rv"), 2);
        assert_eq!(super::part_one("o??v???y"), 5);
        assert_eq!(super::part_one("??bg?v??"), 4);
        assert_eq!(super::part_one("??b?????"), 1);
        assert_eq!(super::part_one("???"), 1);
        assert_eq!(super::part_one(&example(DAY, None)), 16);
        assert_eq!(super::part_one(&example(DAY, 1)), 31);
        assert_eq!(super::part_one(&real(DAY)), 7893);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 29);
        assert_eq!(super::part_two(&example(DAY, 1)), 16);
        assert_eq!(super::part_two(&real(DAY)), 1995);
    }
}
