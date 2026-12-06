//! https://adventofcode.com/2026/day/6

use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy)]
struct Transform {
    swap: bool,
    flip_a: bool,
    flip_b: bool,
    offset: (i64, i64),
}

fn parse(lines: Vec<&str>) -> HashMap<u16, HashSet<u16>> {
    let mut adjacency = HashMap::new();

    for line in lines.iter() {
        if let Some((id, rest)) = line.split_once("-") {
            let id = id.parse().unwrap();

            for n in rest.split(",").map(|n| n.parse().unwrap()) {
                adjacency.entry(id).or_insert(HashSet::new()).insert(n);
                adjacency.entry(n).or_insert(HashSet::new()).insert(id);
            }
        }
    }

    adjacency
}

fn bfs(adjacency: &HashMap<u16, HashSet<u16>>, start: u16) -> HashMap<u16, usize> {
    let mut dist: HashMap<u16, usize> = HashMap::new();
    let mut queue = VecDeque::from([start]);

    dist.insert(start, 0);

    while let Some(v) = queue.pop_front() {
        let d = dist[&v];

        for &n in &adjacency[&v] {
            if dist.contains_key(&n) {
                continue;
            }
            dist.insert(n, d + 1);
            queue.push_back(n);
        }
    }

    dist
}

fn place(adjacency: &HashMap<u16, HashSet<u16>>) -> (HashMap<u16, (i64, i64)>, usize) {
    let n = adjacency.len().isqrt();

    let corners: Vec<u16> = adjacency
        .iter()
        .filter(|(_, ns)| ns.len() == 2)
        .map(|(&v, _)| v)
        .collect();

    let a = corners[0];
    let dist_a = bfs(adjacency, a);
    let b = corners
        .into_iter()
        .find(|c| dist_a[c] == n - 1)
        .expect("no corner adjacent to A");
    let dist_b = bfs(adjacency, b);

    let mut positions: HashMap<u16, (i64, i64)> = HashMap::new();

    for v in adjacency.keys() {
        let r = (dist_a[v] + dist_b[v] - (n - 1)) / 2;
        let c = (dist_a[v] + (n - 1) - dist_b[v]) / 2;

        positions.insert(*v, (r as i64, c as i64));
    }

    (positions, n)
}

fn find_transform(
    positions: &HashMap<u16, (i64, i64)>,
    targets: &HashMap<u16, (i64, i64)>,
) -> Transform {
    for swap in [false, true] {
        for flip_a in [false, true] {
            for flip_b in [false, true] {
                let mut t = Transform {
                    swap,
                    flip_a,
                    flip_b,
                    offset: (0, 0),
                };

                // measure offset from light 1 using zero-offset transform
                let (ax, ay) = apply(t, positions[&1]);
                t.offset = (targets[&1].0 - ax, targets[&1].1 - ay);

                // check the other lights
                if apply(t, positions[&2]) == targets[&2] && apply(t, positions[&3]) == targets[&3]
                {
                    return t;
                }
            }
        }
    }

    panic!("no orientation matches")
}

fn apply(t: Transform, coords: (i64, i64)) -> (i64, i64) {
    let (mut a, mut b) = coords;

    if t.swap {
        (a, b) = (b, a);
    }

    if t.flip_a {
        a = -a;
    }
    if t.flip_b {
        b = -b;
    }

    (a + t.offset.0, b + t.offset.1)
}

pub fn part_one(input: &str) -> u16 {
    let adjacency = parse(input.lines().collect());
    let (positions, n) = place(&adjacency);
    let center = ((n / 2) as i64, (n / 2) as i64);

    positions
        .iter()
        .find(|&(_, &p)| p == center)
        .map(|(&v, _)| v)
        .expect("no vertex at the center")
}

pub fn part_two(input: &str, targets: HashMap<u16, (i64, i64)>, target_light: u16) -> (i64, i64) {
    let adjacency = parse(input.lines().collect());
    let (positions, _) = place(&adjacency);
    let t = find_transform(&positions, &targets);

    apply(t, positions[&target_light])
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};
    use std::collections::HashMap;

    const DAY: u8 = 6;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 6);
        assert_eq!(super::part_one(&real(DAY)), 1024);
    }

    #[test]
    fn part_two() {
        assert_eq!(
            super::part_two(
                &example(DAY, None),
                HashMap::from([(1, (1, 0)), (2, (0, 2)), (3, (2, 0)),]),
                6
            ),
            (1, 1)
        );
        assert_eq!(
            super::part_two(
                &real(DAY),
                HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35)),]),
                2026
            ),
            (34, 52)
        );
    }
}
