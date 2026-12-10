//! <https://adventofcode.com/2026/day/2>

const COLORS: &str = "roygbv";
const RED: usize = 0;

fn colors(input: &str) -> impl Iterator<Item = usize> {
    input
        .chars()
        .map(|c| COLORS.find(c).expect("unknown color"))
}

/// steps from a `from` waypoint to the next `to` waypoint. Same color is a full
/// lap (6 steps).
fn distance(from: usize, to: usize) -> u64 {
    ((to + 5 - from) % 6 + 1) as u64
}

#[must_use]
pub fn part_one(input: &str) -> u64 {
    let mut current = RED;
    let mut total = 0;

    for next in colors(input) {
        total += distance(current, next);
        current = next;
    }

    total
}

#[must_use]
pub fn part_two(input: &str) -> u64 {
    let mut counts = [0u64; 6];
    let mut current = RED;
    let mut total = 0;

    for c in colors(input) {
        counts[c] += 1;
    }

    while let Some(next) = (0..6)
        .filter(|&c| counts[c] > 0)
        .max_by_key(|&c| distance(current, c))
    {
        total += distance(current, next) + 6 * (counts[next] - 1);
        counts[next] = 0;
        current = next;
    }

    total
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 2;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 11);
        assert_eq!(super::part_one("vbgyor"), 30);
        assert_eq!(super::part_one("vvvvvv"), 35);
        assert_eq!(super::part_one(&real(DAY)), 3_559);
    }

    #[test]
    fn part_two() {
        // assert_eq!(super::part_two(&example(DAY, None)), 0);
        assert_eq!(super::part_two("rybryb"), 32);
        assert_eq!(super::part_two("vrvbvg"), 33);
        assert_eq!(super::part_two("groovyyoyo"), 55);
        assert_eq!(super::part_two("roygbvroygbvroygbv"), 103);
        assert_eq!(super::part_two(&real(DAY)), 5_833);
    }
}
