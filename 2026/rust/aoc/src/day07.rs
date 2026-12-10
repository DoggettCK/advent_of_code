//! <https://adventofcode.com/2026/day/7>

use std::collections::{BTreeMap, HashMap};

type Rules = Vec<(String, Rule)>;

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
/// so each equation carries both right-hand sides. Everything is `i128` because elimination
/// multiplies rows together before `combine` divides the common factor back out.
#[derive(Clone)]
struct Equation {
    coefs: BTreeMap<usize, i128>,
    rhs: [i128; 2],
}

impl Equation {
    fn new(terms: &[(usize, i128)], rhs: [i128; 2]) -> Self {
        let mut coefs = BTreeMap::new();

        for &(var, c) in terms {
            *coefs.entry(var).or_insert(0) += c;
        }

        coefs.retain(|_, c| *c != 0);

        Equation { coefs, rhs }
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

fn parse_rules(input: &str) -> Rules {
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
                Rule::At(x, y) => Equation::new(&[(s, 1)], [(*x).into(), (*y).into()]),
                Rule::Offset { from, dx, dy } => {
                    Equation::new(&[(s, 1), (id(from), -1)], [(*dx).into(), (*dy).into()])
                }
                Rule::Between(a, b) => Equation::new(&[(s, 2), (id(a), -1), (id(b), -1)], [0, 0]),
            }
        })
        .collect();

    (equations, ids)
}

/// Gauss-Jordan elimination, one equation at a time. Afterwards, each var has at most one pivot
/// row, and no pivot row mentions another pivot var.
fn eliminate(equations: Vec<Equation>) -> HashMap<usize, Equation> {
    let mut pivots: HashMap<usize, Equation> = HashMap::new();

    for mut eq in equations {
        // Keep substituting until no pivot var is left in this equation
        while let Some(var) = eq.coefs.keys().find(|v| pivots.contains_key(*v)).copied() {
            let pivot = &pivots[&var];
            let c = eq.coefs[&var];

            eq.combine(pivot, pivot.coefs[&var], -c);
        }

        // Nothing left. A redundant rule reduces to `0 = 0`. Anything else contradicts the rest.
        let Some(&var) = eq.coefs.keys().next() else {
            debug_assert_eq!(eq.rhs, [0, 0], "contradictory rule");
            continue;
        };

        // The new pivot var must disappear form the existing pivot rows
        for pivot in pivots.values_mut() {
            if let Some(&c) = pivot.coefs.get(&var) {
                pivot.combine(&eq, eq.coefs[&var], -c);
            }
        }

        pivots.insert(var, eq);
    }

    pivots
}

/// A var is pinned down when its pivot row mentions nothing else and the value is a whole number
/// that fits in an `i64`.
fn located(pivots: &HashMap<usize, Equation>) -> HashMap<usize, (i64, i64)> {
    pivots
        .iter()
        .filter(|(_, eq)| eq.coefs.len() == 1)
        .filter_map(|(&var, eq)| {
            let c = eq.coefs[&var];
            let coord = |r: i128| (r % c == 0).then(|| i64::try_from(r / c).ok()).flatten();
            Some((var, (coord(eq.rhs[0])?, coord(eq.rhs[1])?)))
        })
        .collect()
}

/// Coords of every name the rules pin down
fn solve(input: &str) -> HashMap<String, (i64, i64)> {
    let (equations, ids) = build_equations(&parse_rules(input));
    let located = located(&eliminate(equations));

    ids.into_iter()
        .filter_map(|(name, i)| located.get(&i).map(|&p| (name, p)))
        .collect()
}

#[must_use]
pub fn part_one(input: &str) -> (i64, i64) {
    solve(input)["SHOVEL"]
}

#[must_use]
pub fn part_two(input: &str) -> (i64, i64) {
    solve(input)["X"]
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 7;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), (10_185, 13_797));
        assert_eq!(super::part_one(&real(DAY)), (16_928, 11_365));
    }

    #[test]
    fn part_two() {
        // assert_eq!(super::part_two(&example(DAY, None)), (0, 0));
        assert_eq!(super::part_two(&real(DAY)), (18_939, 17_049));
    }
}
