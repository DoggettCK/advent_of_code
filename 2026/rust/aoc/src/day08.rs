//! https://adventofcode.com/2026/day/8

fn parse(input: &str) -> (&str, usize, usize) {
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

pub fn part_one(input: &str) -> String {
    let (seed, start, length) = parse(input);

    let mut n = 0;
    let mut chars: Vec<char> = seed.chars().collect();

    while chars.len() < start + length {
        let mut chunk: Vec<char> = chars[n..=2 * n].to_vec();
        chunk.reverse();
        chars.extend(chunk);
        n += 1;
    }

    chars[(start - 1)..(start + length - 1)].iter().collect()
}

pub fn part_two(input: &str) -> String {
    let (seed, start, length) = parse(input);
    let start = start as u64 + 100_000_000_000_000;

    (start..start + length as u64)
        .map(|i| char_at(seed.as_bytes(), i - 1) as char) // puzzle is 1-indexed
        .collect()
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
