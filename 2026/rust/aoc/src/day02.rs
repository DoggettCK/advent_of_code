//! https://adventofcode.com/2026/day/2

use std::collections::HashMap;

const KEY: &str = "roygbv";

fn build_lookup() -> [[u64; 6]; 6] {
    let mut lookup: [[u64; 6]; 6] = [[0; 6]; 6];

    lookup[0] = [6, 1, 2, 3, 4, 5];
    for i in 1..=5 {
        lookup[i] = lookup[i - 1]
            .iter()
            .cycle()
            .skip(5)
            .take(6)
            .copied()
            .collect::<Vec<u64>>()
            .try_into()
            .unwrap();
    }

    lookup
}

pub fn part_one(input: &str) -> u64 {
    let lookup = build_lookup();

    let mut result: u64 = 0;
    let mut current: char = KEY.chars().next().unwrap();

    for c in input.chars().into_iter() {
        let idx = KEY.find(c).unwrap();
        result += lookup[KEY.find(current).unwrap()][idx];
        current = c;
    }

    result
}

pub fn part_two(input: &str) -> u64 {
    let lookup = build_lookup();
    let mut result: u64 = 0;
    let mut remaining: HashMap<char, u64> = HashMap::new();

    for c in input.chars() {
        *remaining.entry(c).or_insert(0) += 1;
    }

    let mut current: char = KEY.chars().next().unwrap();

    while !remaining.is_empty() {
        let distances = lookup[KEY.find(current).unwrap()];

        let (next, d) = KEY
            .chars()
            .zip(distances)
            .filter(|(c, _)| remaining.contains_key(c))
            .max_by_key(|(_, d)| *d)
            .unwrap();

        let count = remaining.remove(&next).unwrap();
        result += d + 6 * (count - 1);
        current = next;
    }

    result
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 2;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY)), 11);
        assert_eq!(super::part_one("vbgyor"), 30);
        assert_eq!(super::part_one("vvvvvv"), 35);
        assert_eq!(super::part_one(&real(DAY)), 3559);
    }

    #[test]
    fn part_two() {
        // assert_eq!(super::part_two(&example(DAY)), 0);
        assert_eq!(super::part_two("rybryb"), 32);
        assert_eq!(super::part_two("vrvbvg"), 33);
        assert_eq!(super::part_two("groovyyoyo"), 55);
        assert_eq!(super::part_two("roygbvroygbvroygbv"), 103);
        assert_eq!(super::part_two(&real(DAY)), 5833);
    }
}
