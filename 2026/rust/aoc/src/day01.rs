//! https://adventofcode.com/2026/day/1
use std::cmp::Ordering;
use std::collections::HashMap;

use crate::common::parse_ints;

fn take_k<F>(input: &str, k: usize, comparator: F) -> u64
where
    F: Fn(&u64, &u64) -> Ordering,
{
    let counts: HashMap<i64, u64> =
        parse_ints(input)
            .iter()
            .fold(HashMap::new(), |mut acc, &id| {
                *acc.entry(id).or_insert(0) += 1;
                acc
            });

    let frequencies: HashMap<u64, Vec<i64>> =
        counts
            .into_iter()
            .fold(HashMap::new(), |mut acc, (id, count)| {
                acc.entry(count).or_insert_with(Vec::new).push(id);
                acc
            });

    let mut by_count: Vec<(u64, Vec<i64>)> = frequencies.into_iter().collect();

    by_count.sort_unstable_by(|a, b| comparator(&a.0, &b.0));

    by_count
        .into_iter()
        .flat_map(|(_, ids)| ids)
        .take(k)
        .map(|id| id as u64)
        .product()
}

pub fn part_one(input: &str) -> u64 {
    take_k(input, 3, |a, b| b.cmp(a)) // highest count first
}

pub fn part_two(input: &str) -> u64 {
    take_k(input, 3, |a, b| a.cmp(b)) // lowest count first
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 1;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY)), 186276);
        assert_eq!(super::part_one(&real(DAY)), 239018234);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY)), 193050);
        assert_eq!(super::part_two(&real(DAY)), 136246968);
    }
}
