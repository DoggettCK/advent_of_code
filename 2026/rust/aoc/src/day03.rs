//! https://adventofcode.com/2026/day/3

use std::collections::HashSet;

use crate::common::lines;

pub fn part_one(input: &str) -> u64 {
    let mut points: HashSet<(usize, usize)> = HashSet::new();
    let mut candidates: HashSet<((usize, usize), (usize, usize))> = HashSet::new();

    for (r, line) in lines(input).iter().enumerate() {
        let mut seen_this_line: HashSet<usize> = HashSet::new();

        for (c, ch) in line.chars().enumerate() {
            if ch != '#' {
                continue;
            }

            // All previously seen points will have lower X/Y, figure out rects
            for c1 in seen_this_line.iter() {
                let top_left = (r, *c1);
                let width = c - c1;
                let bottom_right = (r + width, c);

                candidates.insert((top_left, bottom_right));
            }

            points.insert((r, c));
            seen_this_line.insert(c);
        }
    }

    let mut count = 0;

    for (top_left, bottom_right) in candidates {
        let top_right = (top_left.0, bottom_right.1);
        let bottom_left = (bottom_right.0, top_left.1);

        if points.contains(&top_left)
            && points.contains(&top_right)
            && points.contains(&bottom_left)
            && points.contains(&bottom_right)
        {
            count += 1;
        }
    }
    count
}

pub fn part_two(_input: &str) -> u64 {
    todo!()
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
        assert_eq!(super::part_two(&example(DAY, None)), 0);
        assert_eq!(super::part_two(&real(DAY)), 0);
    }
}
