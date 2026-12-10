//! <https://adventofcode.com/2026/day/1>
use std::cmp::Ordering;
use std::collections::HashMap;

use crate::common::parse_ints;

/// Product of the first `k` ids after sorting them by how often they appear,
/// with `compare` deciding the ordering of the counts, i.e. k-highest or
/// k-lowest.
fn product_by_count(input: &str, k: usize, compare: impl Fn(&u64, &u64) -> Ordering) -> u64 {
    let mut counts: HashMap<i64, u64> = HashMap::new();

    for id in parse_ints(input) {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<(i64, u64)> = counts.into_iter().collect();
    by_count.sort_unstable_by(|(_, a), (_, b)| compare(a, b));

    by_count
        .into_iter()
        .take(k)
        .map(|(id, _)| u64::try_from(id).expect("ids should be non-negative"))
        .product()
}

#[must_use]
pub fn part_one(input: &str) -> u64 {
    product_by_count(input, 3, |a, b| b.cmp(a)) // highest count first
}

#[must_use]
pub fn part_two(input: &str) -> u64 {
    product_by_count(input, 3, u64::cmp) // lowest count first
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 1;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 186_276);
        assert_eq!(super::part_one(&real(DAY)), 239_018_234);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 193_050);
        assert_eq!(super::part_two(&real(DAY)), 136_246_968);
    }
}
