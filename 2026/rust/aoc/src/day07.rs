//! https://adventofcode.com/2026/day/7

use std::collections::{BTreeMap, HashMap};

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

/// One linear equation: `sum(coef * variable) = rhs`. The x/y coords share the same coefficients,
/// so each equation carries both right-hand sides.
#[derive(Clone)]
struct Equation {
    coefs: BTreeMap<usize, i128>,
    rhs: [i128; 2],
}

impl Equation {
    fn new(terms: &[(usize, i128)], rhs: [i64; 2]) -> Self {
        let mut coefs = BTreeMap::new();

        for &(var, c) in terms {
            *coefs.entry(var).or_insert(0) += c;
        }

        coefs.retain(|_, c| *c != 0);

        Equation {
            coefs,
            rhs: rhs.map(i128::from),
        }
    }

    /// Replaces `self` with `k_self * self + k_other * other`, then divides out the common factor
    /// so the numbers stay small.
    fn combine(&mut self, other: &Equation, k_self: i128, k_other: i128) {
        self.coefs.values_mut().for_each(|c| *c *= k_self);

        for (&var, &c) in &other.coefs {
            *self.coefs.entry(var).or_insert(0) += k_other * c;
        }

        self.coefs.retain(|_, c| *c != 0);

        for i in 0..2 {
            self.rhs[i] = self.rhs[i] * k_self + other.rhs[i] * k_other;
        }

        let g = self
            .coefs
            .values()
            .chain(&self.rhs)
            .fold(0, |g, &x| gcd(g, x));

        if g > 1 {
            self.coefs.values_mut().for_each(|c| *c /= g);
            self.rhs.iter_mut().for_each(|r| *r /= g);
        }
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn parse_rules(input: &str) -> Vec<(String, Rule)> {
    input
        .lines()
        .map(|line| {
            let (name, rule) = line.split_once(" is ").unwrap();
            (name.to_string(), rule.parse().unwrap())
        })
        .collect()
}

/// Turn the rules into equations over name indexes. Returns the equations and the name table.
fn build_equations(rules: &[(String, Rule)]) -> (Vec<Equation>, HashMap<String, usize>) {
    let mut ids: HashMap<String, usize> = HashMap::new();

    let mut id = |name: &str| {
        let next = ids.len();
        *ids.entry(name.to_string()).or_insert(next)
    };

    let equations = rules
        .iter()
        .map(|(name, rule)| {
            let s = id(name);
            match rule {
                Rule::At(x, y) => Equation::new(&[(s, 1)], [*x, *y]),
                Rule::Offset { from, dx, dy } => {
                    Equation::new(&[(s, 1), (id(from), -1)], [*dx, *dy])
                }
                Rule::Between(a, b) => Equation::new(&[(s, 2), (id(a), -1), (id(b), -1)], [0, 0]),
            }
        })
        .collect();

    (equations, ids)
}

/// Gauss-Jordan elimination, one equation at a time. Every var ends up in at most one pivot row,
/// and no pivot row mentions another pivot var. A name is located when its pivot row has no other
/// vars left, and the division comes out whole.
fn solve(rules: &[(String, Rule)]) -> HashMap<String, (i64, i64)> {
    let (equations, ids) = build_equations(rules);
    let mut pivots: HashMap<usize, Equation> = HashMap::new();

    for mut eq in equations {
        // sub out every var that already has a pivot row
        let known: Vec<usize> = eq
            .coefs
            .keys()
            .copied()
            .filter(|v| pivots.contains_key(v))
            .collect();

        for var in known {
            if let Some(&c) = eq.coefs.get(&var) {
                let pivot = &pivots[&var];
                eq.combine(pivot, pivot.coefs[&var], -c);
            }
        }

        //  nothing left means this equation told us nothing new
        let Some(&var) = eq.coefs.keys().next() else {
            continue;
        };

        // remove the new pivot var from the existing pivot rows
        for pivot in pivots.values_mut() {
            if let Some(&c) = pivot.coefs.get(&var) {
                pivot.combine(&eq, eq.coefs[&var], -c);
            }
        }

        pivots.insert(var, eq);
    }

    let located: HashMap<usize, (i64, i64)> = pivots
        .into_iter()
        .filter(|(var, eq)| eq.coefs.len() == 1 && eq.rhs.iter().all(|r| r % eq.coefs[var] == 0))
        .map(|(var, eq)| {
            let c = eq.coefs[&var];
            (var, ((eq.rhs[0] / c) as i64, (eq.rhs[1] / c) as i64))
        })
        .collect();

    ids.into_iter()
        .filter_map(|(name, i)| located.get(&i).map(|&p| (name, p)))
        .collect()
}

pub fn part_one(input: &str) -> (i64, i64) {
    solve(&parse_rules(input))["SHOVEL"]
}

pub fn part_two(input: &str) -> (i64, i64) {
    solve(&parse_rules(input))["X"]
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
        assert_eq!(super::part_two(&real(DAY)), (18939, 17049));
    }
}
