//! <https://adventofcode.com/2026/day/4>

#[must_use]
pub fn part_one(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| min_period(line.as_bytes()))
        .sum()
}

#[must_use]
pub fn part_two(input: &str) -> usize {
    let bytes: Vec<u8> = input.bytes().filter(|b| b"?roygbv".contains(b)).collect();

    min_period(&bytes)
}

/// smallest instruction count whose repetition matches every known color
fn min_period(s: &[u8]) -> usize {
    (1..=s.len())
        .find(|&p| period_works(s, p))
        .unwrap_or(s.len())
}

fn period_works(s: &[u8], period: usize) -> bool {
    let mut groups = vec![None; period];

    s.iter()
        .enumerate()
        .filter(|&(_, &b)| b != b'?')
        .all(|(i, &b)| *groups[i % period].get_or_insert(b) == b)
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
        assert_eq!(super::part_one(&real(DAY)), 7_893);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 29);
        assert_eq!(super::part_two(&example(DAY, 1)), 16);
        assert_eq!(super::part_two(&real(DAY)), 1_995);
    }
}
