//! https://adventofcode.com/2026/day/6

use std::collections::{HashMap, HashSet, VecDeque};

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

fn place(adjacency: &HashMap<u16, HashSet<u16>>) -> (HashMap<(usize, usize), u16>, usize) {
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

    let mut positions: HashMap<(usize, usize), u16> = HashMap::new();

    for v in adjacency.keys() {
        let r = (dist_a[v] + dist_b[v] - (n - 1)) / 2;
        let c = (dist_a[v] + (n - 1) - dist_b[v]) / 2;

        positions.insert((r, c), *v);
    }

    (positions, n)
}

pub fn part_one(input: &str) -> u16 {
    let adjacency = parse(input.lines().collect());
    let (positions, n) = place(&adjacency);

    positions[&(n / 2, n / 2)]
}

pub fn part_two(_input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 6;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 6);
        assert_eq!(super::part_one(&real(DAY)), 1024);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 0);
        assert_eq!(super::part_two(&real(DAY)), 0);
    }
}
