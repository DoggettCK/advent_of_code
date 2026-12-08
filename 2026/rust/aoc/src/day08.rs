//! https://adventofcode.com/2026/day/8

fn parse(input: &str) -> (&str, u64, u64) {
    let (mut seed, mut start, mut length) = ("", 0, 0);
    for line in input.lines() {
        let (key, value) = line.split_once(": ").unwrap();
        match key {
            "Seed" => seed = value,
            "Password start" => start = value.parse().unwrap(),
            "Password length" => length = value.parse().unwrap(),
            _ => panic!("unexpected line: {line}"),
        }
    }

    (seed, start, length)
}

fn char_at(seed: &[u8], p: u64) -> u8 {
    let l = seed.len() as u64;

    if p < l {
        return seed[p as usize];
    }

    let q = p - l; // distance past end of seed
    // block starts at n(n+1)/2, measured in q
    // find largest n such that n(n+1)/2 <= q
    // n*n + n - 2q <= 0
    // quadratic formula => n = (-1 + sqrt(1 + 8q)) / 2
    let n = ((1 + 8 * q).isqrt() - 1) / 2;
    // how far into block n are we?
    let j = q - n * (n + 1) / 2;

    // block n is the reverse of chars[n..=2n],
    // so the char at offset j is chars[2n - j]
    char_at(seed, 2 * n - j)
}

fn solve(input: &str, offset: u64) -> String {
    let (seed, start, length) = parse(input);
    let start = start + offset;

    (start..start + length)
        .map(|i| char_at(seed.as_bytes(), i - 1) as char) // puzzle is 1-indexed
        .collect()
}

pub fn part_one(input: &str) -> String {
    solve(input, 0)
}

pub fn part_two(input: &str) -> String {
    solve(input, 100_000_000_000_000)
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 8;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), "dceacbed");
        assert_eq!(super::part_one(&real(DAY)), "dctjhkfcdrjhdctj");
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), "edebcaac");
        assert_eq!(super::part_two(&real(DAY)), "kfcthjrdkfcchkfc");
    }
}
