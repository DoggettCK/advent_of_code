//! <https://adventofcode.com/2026/day/8>

const PART_ONE_OFFSET: u64 = 0;
const PART_TWO_OFFSET: u64 = 100_000_000_000_000;

fn parse(input: &str) -> (&str, u64, u64) {
    let (mut seed, mut start, mut length) = (None, None, None);
    for line in input.lines() {
        let (key, value) = line.split_once(": ").unwrap();

        match key {
            "Seed" => seed = Some(value),
            "Password start" => start = Some(value.parse().unwrap()),
            "Password length" => length = Some(value.parse().unwrap()),
            _ => panic!("unexpected line: {line}"),
        }
    }

    (
        seed.expect("missing seed"),
        start.expect("missing start"),
        length.expect("missing length"),
    )
}

/// Largest `n` with `n(n+1)/2 <= q`, from the positive root of `n*n + n - 2q = 0`.
fn triangular_root(q: u64) -> u64 {
    ((1 + 8 * q).isqrt() - 1) / 2
}

fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let seed_len = seed.len() as u64;

    while p >= seed_len {
        let q = p - seed_len; // distance past end of seed
        let n = triangular_root(q);
        let j = q - n * (n + 1) / 2; // how far into block n are we?
        p = 2 * n - j; // block n is chars[n..=2n] reversed
    }

    seed[usize::try_from(p).expect("p < seed.len() after the loop")]
}

fn solve(input: &str, offset: u64) -> String {
    let (seed, start, length) = parse(input);
    let first = start + offset - 1;

    (first..first + length)
        .map(|p| char_at(seed.as_bytes(), p) as char)
        .collect()
}

#[must_use]
pub fn part_one(input: &str) -> String {
    solve(input, PART_ONE_OFFSET)
}

#[must_use]
pub fn part_two(input: &str) -> String {
    solve(input, PART_TWO_OFFSET)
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
