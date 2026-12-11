//! <https://adventofcode.com/2026/day/11>

use std::collections::BTreeMap;

const INF: i128 = 1_000_000_000_000_000_000_000_000_000_000; // 1e30

#[derive(Debug, Copy, Clone)]
struct Segment {
    lo: i128,
    hi: i128,
    mult: i128,
}

impl Segment {
    /// Intersect with `lo..=hi`, or `None` if nothing is left.
    fn clip(self, lo: i128, hi: i128) -> Option<Segment> {
        let (l, h) = (self.lo.max(lo), self.hi.min(hi));
        (l <= h).then_some(Segment {
            lo: l,
            hi: h,
            ..self
        })
    }

    /// acc = acc + c
    fn shift(self, c: i128) -> Segment {
        Segment {
            lo: self.lo + c,
            hi: self.hi + c,
            ..self
        }
    }

    /// acc = c - acc (the ends swap, so lo <= hi still holds)
    fn reflect(self, c: i128) -> Segment {
        Segment {
            lo: c - self.hi,
            hi: c - self.lo,
            ..self
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Comparator {
    GreaterThan(i64),
    LessThan(i64),
}

#[derive(Debug, Copy, Clone)]
enum Command {
    Add(i64),
    Subtract(i64),
    ConditionalAdd(i64, Comparator),
    ConditionalSubtract(i64, Comparator),
}

fn parse(input: &str) -> Vec<Command> {
    let mut commands = vec![];

    for line in input.lines() {
        let command: Command = match line.split_once(" if acc ") {
            Some((op, cond)) => {
                let comparator: Comparator;

                if let Some(conditional) = cond.strip_prefix("> ") {
                    comparator = Comparator::GreaterThan(conditional.parse().unwrap());
                } else if let Some(conditional) = cond.strip_prefix("< ") {
                    comparator = Comparator::LessThan(conditional.parse().unwrap());
                } else {
                    panic!("invalid comparison statement")
                }

                if let Some(value) = op.strip_prefix("acc = acc + ") {
                    Command::ConditionalAdd(value.parse().unwrap(), comparator)
                } else if let Some(value) = op
                    .strip_prefix("acc = ")
                    .and_then(|r| r.strip_suffix(" - acc"))
                {
                    Command::ConditionalSubtract(value.parse().unwrap(), comparator)
                } else {
                    panic!("invalid command: {op}");
                }
            }
            _ => {
                if let Some(value) = line.strip_prefix("acc = acc + ") {
                    Command::Add(value.parse().unwrap())
                } else if let Some(value) = line
                    .strip_prefix("acc = ")
                    .and_then(|r| r.strip_suffix(" - acc"))
                {
                    Command::Subtract(value.parse().unwrap())
                } else {
                    panic!("invalid command: {line}");
                }
            }
        };
        commands.push(command);
    }

    commands
}

/// Turn possibly-overlapping segments into disjoint ones, summing the multiplicities where they
/// overlap, and coalescing equal neighbors.
fn merge(segments: &[Segment]) -> Vec<Segment> {
    // position -> net change in multiplicity starting at that position
    let mut delta: BTreeMap<i128, i128> = BTreeMap::new();

    for segment in segments {
        *delta.entry(segment.lo).or_insert(0) += segment.mult;
        *delta.entry(segment.hi + 1).or_insert(0) -= segment.mult;
    }

    let points: Vec<(i128, i128)> = delta.into_iter().collect();
    let mut out: Vec<Segment> = Vec::new();
    let mut running = 0;

    // windows(2) stops before the last key, whose delta just returns the running total to zero.
    for w in points.windows(2) {
        let (p, d) = w[0];
        let next = w[1].0;

        running += d;
        if running == 0 {
            continue;
        }

        match out.last_mut() {
            Some(last) if last.hi == p - 1 && last.mult == running => last.hi = next - 1,
            _ => out.push(Segment {
                lo: p,
                hi: next - 1,
                mult: running,
            }),
        }
    }

    out
}

/// One conditional command: the non-firing half stays put, the firing half goes through `apply`,
/// then the two are merged.
fn conditional_step(
    segments: &[Segment],
    cmp: Comparator,
    apply: impl Fn(Segment) -> Segment,
) -> Vec<Segment> {
    // ((no-fire range), (fire range)), both inclusive
    let ((nf_lo, nf_hi), (f_lo, f_hi)) = match cmp {
        Comparator::GreaterThan(t) => {
            let t = i128::from(t);
            ((-INF, t), (t + 1, INF))
        }
        Comparator::LessThan(t) => {
            let t = i128::from(t);
            ((t, INF), (-INF, t - 1))
        }
    };

    let mut pieces = Vec::with_capacity(segments.len() * 2);
    for &segment in segments {
        if let Some(a) = segment.clip(nf_lo, nf_hi) {
            pieces.push(a);
        }
        if let Some(b) = segment.clip(f_lo, f_hi) {
            pieces.push(apply(b));
        }
    }

    merge(&pieces)
}

#[must_use]
pub fn part_one(input: &str) -> i64 {
    let commands = parse(input);
    let mut acc = 2_026;

    for command in commands {
        match command {
            Command::Add(val) => acc += val,
            Command::Subtract(val) => acc = val - acc,
            Command::ConditionalAdd(val, comparator) => match comparator {
                Comparator::GreaterThan(gt_val) if acc > gt_val => acc += val,
                Comparator::LessThan(lt_val) if acc < lt_val => acc += val,
                _ => {}
            },
            Command::ConditionalSubtract(val, comparator) => match comparator {
                Comparator::GreaterThan(gt_val) if acc > gt_val => acc = val - acc,
                Comparator::LessThan(lt_val) if acc < lt_val => acc = val - acc,
                _ => {}
            },
        }
    }

    acc
}

#[must_use]
pub fn part_two(input: &str) -> u128 {
    const TARGET: i128 = 2_026;

    let mut segments = vec![Segment {
        lo: -INF,
        hi: INF,
        mult: 1,
    }];

    for command in parse(input) {
        segments = match command {
            // These keep sements disjoint, so no merge is needed.
            Command::Add(c) => segments.iter().map(|s| s.shift(i128::from(c))).collect(),
            Command::Subtract(c) => segments.iter().map(|s| s.reflect(i128::from(c))).collect(),
            Command::ConditionalAdd(c, cmp) => {
                conditional_step(&segments, cmp, |s| s.shift(i128::from(c)))
            }
            Command::ConditionalSubtract(c, cmp) => {
                conditional_step(&segments, cmp, |s| s.reflect(i128::from(c)))
            }
        };
    }

    segments
        .iter()
        .find(|s| s.lo <= TARGET && TARGET <= s.hi)
        .map_or(0, |s| s.mult.cast_unsigned())
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 11;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 3_545);
        assert_eq!(super::part_one(&real(DAY)), 6_239_292);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 40);
        assert_eq!(super::part_two(&real(DAY)), 188_454_573_667_360);
    }
}
