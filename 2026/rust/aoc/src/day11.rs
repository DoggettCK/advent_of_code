//! <https://adventofcode.com/2026/day/11>

use std::collections::BTreeMap;

const INF: i128 = 10i128.pow(30);
const TARGET: i128 = 2_026;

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
    GreaterThan(i128),
    LessThan(i128),
}

impl Comparator {
    fn holds(self, acc: i128) -> bool {
        match self {
            Comparator::GreaterThan(t) => acc > t,
            Comparator::LessThan(t) => acc < t,
        }
    }

    /// ((no-fire range), (fire range)), both inclusive
    fn ranges(self) -> ((i128, i128), (i128, i128)) {
        match self {
            Comparator::GreaterThan(t) => ((-INF, t), (t + 1, INF)),
            Comparator::LessThan(t) => ((t, INF), (-INF, t - 1)),
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Op {
    Add(i128), // acc = acc + c
    Sub(i128), // acc = c - acc
}

impl Op {
    fn apply(self, acc: i128) -> i128 {
        match self {
            Op::Add(c) => acc + c,
            Op::Sub(c) => c - acc,
        }
    }

    fn apply_segment(self, s: Segment) -> Segment {
        match self {
            Op::Add(c) => s.shift(c),
            Op::Sub(c) => s.reflect(c),
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct Command {
    op: Op,
    cond: Option<Comparator>, // None = always fires
}

fn parse_op(s: &str) -> Op {
    if let Some(v) = s.strip_prefix("acc = acc + ") {
        Op::Add(v.parse().unwrap())
    } else if let Some(v) = s
        .strip_prefix("acc = ")
        .and_then(|r| r.strip_suffix(" - acc"))
    {
        Op::Sub(v.parse().unwrap())
    } else {
        panic!("invalid command: {s}")
    }
}

fn parse_comparator(s: &str) -> Comparator {
    if let Some(v) = s.strip_prefix("> ") {
        Comparator::GreaterThan(v.parse().unwrap())
    } else if let Some(v) = s.strip_prefix("< ") {
        Comparator::LessThan(v.parse().unwrap())
    } else {
        panic!("invalid comparison: {s}")
    }
}

fn parse(input: &str) -> Vec<Command> {
    input
        .lines()
        .map(|line| {
            let (op, cond) = match line.split_once(" if acc ") {
                Some((op, cond)) => (op, Some(parse_comparator(cond))),
                None => (line, None),
            };
            Command {
                op: parse_op(op),
                cond,
            }
        })
        .collect()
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

/// One conditional command: the non-firing half stays put, the firing half goes through `op`, then
/// the two are merged.
fn conditional_step(segments: &[Segment], cmp: Comparator, op: Op) -> Vec<Segment> {
    let ((nf_lo, nf_hi), (f_lo, f_hi)) = cmp.ranges();

    let mut pieces = Vec::with_capacity(segments.len() * 2);

    for &segment in segments {
        if let Some(a) = segment.clip(nf_lo, nf_hi) {
            pieces.push(a);
        }
        if let Some(b) = segment.clip(f_lo, f_hi) {
            pieces.push(op.apply_segment(b));
        }
    }

    merge(&pieces)
}

#[must_use]
pub fn part_one(input: &str) -> i128 {
    parse(input).iter().fold(TARGET, |acc, cmd| {
        if cmd.cond.is_none_or(|c| c.holds(acc)) {
            cmd.op.apply(acc)
        } else {
            acc
        }
    })
}

#[must_use]
pub fn part_two(input: &str) -> u128 {
    let mut segments = vec![Segment {
        lo: -INF,
        hi: INF,
        mult: 1,
    }];

    for cmd in parse(input) {
        segments = match cmd.cond {
            // An unconditional op keeps segments disjoint, so no merge is needed.
            None => segments.iter().map(|&s| cmd.op.apply_segment(s)).collect(),
            Some(cmp) => conditional_step(&segments, cmp, cmd.op),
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
