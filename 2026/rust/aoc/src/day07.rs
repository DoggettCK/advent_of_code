//! https://adventofcode.com/2026/day/7

use std::collections::HashMap;

enum Rule {
    At(i64, i64),
    Offset { from: String, dx: i64, dy: i64 },
    Between(String, String),
}

impl std::str::FromStr for Rule {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let num = |t: &str| t.parse().map_err(|_| format!("bad number in {s}"));
        let pair = |t: &str| -> Result<(i64, i64), String> {
            let (x, y) = t
                .split_once(',')
                .ok_or_else(|| format!("bad pair in {s}"))?;
            Ok((num(x)?, num(y)?))
        };

        if let Some(xy) = s.strip_prefix("at ") {
            let (x, y) = pair(xy)?;
            Ok(Rule::At(x, y))
        } else if let Some(ab) = s.strip_prefix("between ") {
            let (a, b) = ab
                .split_once(" and ")
                .ok_or_else(|| format!("bad rule: {s}"))?;
            Ok(Rule::Between(a.to_string(), b.to_string()))
        } else if let Some((d, from)) = s.split_once(" from ") {
            let (dx, dy) = pair(d)?;

            Ok(Rule::Offset {
                from: from.to_string(),
                dx,
                dy,
            })
        } else {
            Err(format!("bad rule: {s}"))
        }
    }
}

type Rules = HashMap<String, Rule>;

fn locate(name: &str, rules: &Rules, cache: &mut HashMap<String, (i64, i64)>) -> (i64, i64) {
    if let Some(&p) = cache.get(name) {
        return p;
    }

    let p = match &rules[name] {
        Rule::At(x, y) => (*x, *y),
        Rule::Offset { from, dx, dy } => {
            let (x, y) = locate(from, rules, cache);
            (x + dx, y + dy)
        }
        Rule::Between(a, b) => {
            let (ax, ay) = locate(a, rules, cache);
            let (bx, by) = locate(b, rules, cache);

            ((ax + bx) / 2, (ay + by) / 2)
        }
    };

    cache.insert(name.to_string(), p);

    p
}

fn parse_rules(input: &str) -> Rules {
    input
        .lines()
        .map(|line| {
            let (name, rule) = line.split_once(" is ").unwrap();
            (name.to_string(), rule.parse().unwrap())
        })
        .collect()
}

pub fn part_one(input: &str) -> (i64, i64) {
    let rules = parse_rules(input);
    let mut cache: HashMap<String, (i64, i64)> = HashMap::new();

    locate("SHOVEL", &rules, &mut cache)
}

pub fn part_two(input: &str) -> (i64, i64) {
    // let rules = parse_rules(input);
    // let mut cache: HashMap<String, (i64, i64)> = HashMap::new();

    todo!()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 7;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), (10185, 13797));
        assert_eq!(super::part_one(&real(DAY)), (16928, 11365));
    }

    #[test]
    fn part_two() {
        // assert_eq!(super::part_two(&example(DAY, None)), (0, 0));
        assert_eq!(super::part_two(&real(DAY)), (0, 0));
    }
}
