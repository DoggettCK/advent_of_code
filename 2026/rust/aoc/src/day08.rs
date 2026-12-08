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

pub fn part_one(input: &str) -> String {
    let (seed, start, length) = parse(input);

    let mut n = 0;
    let mut chars: Vec<char> = seed.chars().collect();

    while chars.len() < start + length {
        let mut chunk: Vec<char> = chars[n..n + n + 1].to_vec();
        chunk.reverse();
        chars.extend(chunk);
        n += 1;
    }

    chars[(start - 1)..(start + length - 1)].iter().collect()
}

pub fn part_two(_input: &str) -> &str {
    todo!()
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
        assert_eq!(super::part_two(&example(DAY, None)), "");
        assert_eq!(super::part_two(&real(DAY)), "");
    }
}
