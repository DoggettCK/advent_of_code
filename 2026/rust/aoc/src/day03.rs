//! https://adventofcode.com/2026/day/3

use std::collections::HashSet;

use crate::common::lines;

pub fn part_one(input: &str) -> u64 {
    let mut points: HashSet<(isize, isize)> = HashSet::new();
    let mut candidates: HashSet<((isize, isize), (isize, isize))> = HashSet::new();

    for (r, line) in lines(input).iter().enumerate() {
        let r = r as isize;
        let mut seen_this_line: HashSet<isize> = HashSet::new();

        for (c, ch) in line.chars().enumerate() {
            if ch != '#' {
                continue;
            }
            let c = c as isize;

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

pub fn part_two(input: &str) -> u64 {
    let mut points: HashSet<(isize, isize)> = HashSet::new();
    let mut candidates: HashSet<((isize, isize), (isize, isize))> = HashSet::new();

    for (r, line) in lines(input).iter().enumerate() {
        let r = r as isize;

        for (c, ch) in line.chars().enumerate() {
            if ch != '#' {
                continue;
            }
            let c = c as isize;

            // pair with every earlier point, treating each pair as a diagonal
            for &p1 in points.iter() {
                candidates.insert((p1, (r, c)));
            }

            points.insert((r, c));
        }
    }

    let mut count = 0;

    for ((r1, c1), (r2, c2)) in candidates {
        let (dr, dc) = (r2 - r1, c2 - c1);

        // odd sum means the other corners fall between grid cells
        if (dr + dc) % 2 != 0 {
            continue;
        }

        let p3 = ((r1 + r2 - dc) / 2, (c1 + c2 + dr) / 2);
        let p4 = ((r1 + r2 + dc) / 2, (c1 + c2 - dr) / 2);

        if points.contains(&p3) && points.contains(&p4) {
            count += 1;
        }
    }

    // each square has two diagonals, so is counted twice
    count / 2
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
