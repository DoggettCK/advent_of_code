//! <https://adventofcode.com/2026/day/3>

use std::collections::HashSet;

use crate::common::lines;

#[must_use]
pub fn part_one(input: &str) -> u64 {
    // axis-aligned squares have 45-degree diagonals
    count_squares(input, |dr, dc| dr == dc)
}

#[must_use]
pub fn part_two(input: &str) -> u64 {
    // any diagonal is fine
    count_squares(input, |_, _| true)
}

/// pair points as square diags and check for the other two points by rotating
/// the diagonal. `allow` filters which diagonal directions `(dr, dc)` to consider.
fn count_squares(input: &str, allow: impl Fn(isize, isize) -> bool) -> u64 {
    let points = parse(input);
    let mut count = 0;

    for &(r1, c1) in &points {
        for &(r2, c2) in &points {
            let (dr, dc) = (r2 - r1, c2 - c1);

            // only consider one direction of the diagonal, and only positive
            // deltas, so we don't double-count squares
            if dr <= 0 || dc < 0 || !allow(dr, dc) {
                continue;
            }

            // odd sum means the other corners fall between grid cells, ignore them
            if (dr + dc) % 2 != 0 {
                continue;
            }

            let p3 = ((r1 + r2 - dc) / 2, (c1 + c2 + dr) / 2);
            let p4 = ((r1 + r2 + dc) / 2, (c1 + c2 - dr) / 2);

            if points.contains(&p3) && points.contains(&p4) {
                count += 1;
            }
        }
    }

    count
}

fn parse(input: &str) -> HashSet<(isize, isize)> {
    lines(input)
        .iter()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, ch)| ch == '#')
                .map(move |(c, _)| (r.cast_signed(), c.cast_signed()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 3;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, 1)), 1);
        assert_eq!(super::part_one(&example(DAY, 2)), 1);
        assert_eq!(super::part_one(&example(DAY, 3)), 1);
        assert_eq!(super::part_one(&example(DAY, 4)), 1);
        assert_eq!(super::part_one(&example(DAY, 5)), 2);
        assert_eq!(super::part_one(&example(DAY, 6)), 2);
        assert_eq!(super::part_one(&example(DAY, 7)), 2);
        assert_eq!(super::part_one(&example(DAY, 8)), 2);
        assert_eq!(super::part_one(&example(DAY, 9)), 5);
        assert_eq!(super::part_one(&example(DAY, 10)), 30);
        assert_eq!(super::part_one(&real(DAY)), 267);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, 11)), 1);
        assert_eq!(super::part_two(&example(DAY, 12)), 1);
        assert_eq!(super::part_two(&example(DAY, 13)), 1);
        assert_eq!(super::part_two(&example(DAY, 14)), 1);
        assert_eq!(super::part_two(&example(DAY, 15)), 6);
        assert_eq!(super::part_two(&example(DAY, 16)), 6);
        assert_eq!(super::part_two(&example(DAY, 17)), 5);
        assert_eq!(super::part_two(&example(DAY, 18)), 196);
        assert_eq!(super::part_two(&real(DAY)), 893);
    }
}
