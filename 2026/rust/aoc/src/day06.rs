//! <https://adventofcode.com/2026/day/6>

use std::collections::{HashMap, HashSet, VecDeque};

type Graph = HashMap<u16, HashSet<u16>>;
type Point = (i64, i64);

#[derive(Clone, Copy)]
struct Orientation {
    swap: bool,
    flip_a: bool,
    flip_b: bool,
}

impl Orientation {
    fn apply(self, (mut a, mut b): Point) -> Point {
        if self.swap {
            (a, b) = (b, a);
        }

        if self.flip_a {
            a = -a;
        }

        if self.flip_b {
            b = -b;
        }

        (a, b)
    }
}

struct Transform {
    orientation: Orientation,
    offset: Point,
}

impl Transform {
    fn apply(&self, p: Point) -> Point {
        let (a, b) = self.orientation.apply(p);

        (a + self.offset.0, b + self.offset.1)
    }

    /// Finds the rotation/reflection and translation that puts every target light at its required
    /// coordinates.
    fn fit(positions: &HashMap<u16, Point>, targets: &[(u16, Point)]) -> Transform {
        // Light used to measure the translation. The rest are verified.
        let (anchor, anchor_target) = targets[0];

        for swap in [false, true] {
            for flip_a in [false, true] {
                for flip_b in [false, true] {
                    let orientation = Orientation {
                        swap,
                        flip_a,
                        flip_b,
                    };
                    let (ax, ay) = orientation.apply(positions[&anchor]);
                    let offset = (anchor_target.0 - ax, anchor_target.1 - ay);
                    let t = Transform {
                        orientation,
                        offset,
                    };

                    if targets
                        .iter()
                        .all(|&(id, want)| t.apply(positions[&id]) == want)
                    {
                        return t;
                    }
                }
            }
        }
        panic!("no orientation matches!")
    }
}

fn parse(input: &str) -> Graph {
    let mut adjacency: Graph = Graph::new();

    for line in input.lines() {
        if let Some((id, rest)) = line.split_once('-') {
            let id = id.parse().unwrap();

            for n in rest.split(',').map(|n| n.parse().unwrap()) {
                adjacency.entry(id).or_default().insert(n);
                adjacency.entry(n).or_default().insert(id);
            }
        }
    }

    adjacency
}

fn bfs(adjacency: &Graph, start: u16) -> HashMap<u16, usize> {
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

/// Find the corners, which should be the only four that have two connections. Pick one adjacent
/// corner, then find the distances from each, and use those to figure out the row/column for each
/// vertex in the adjacency graph.
fn place(adjacency: &Graph) -> HashMap<u16, Point> {
    let side = adjacency.len().isqrt();
    let last = side - 1;

    let corners: Vec<u16> = adjacency
        .iter()
        .filter(|(_, ns)| ns.len() == 2)
        .map(|(&v, _)| v)
        .collect();

    let a = corners[0];
    let dist_a = bfs(adjacency, a);
    let b = corners
        .into_iter()
        .find(|c| dist_a[c] == last)
        .expect("no corner adjacent to A");
    let dist_b = bfs(adjacency, b);

    adjacency
        .keys()
        .map(|vertex| {
            let r = (dist_a[vertex] + dist_b[vertex] - last) / 2;
            let c = (dist_a[vertex] + last - dist_b[vertex]) / 2;

            (*vertex, (to_i64(r), to_i64(c)))
        })
        .collect()
}

fn to_i64(n: usize) -> i64 {
    i64::try_from(n).expect("grid coordinate fits in i64")
}

/// # Panics
///
/// If no vertex sits at the center of the grid.
#[must_use]
pub fn part_one(input: &str) -> u16 {
    let adjacency = parse(input);
    let n = adjacency.len().isqrt();
    let positions = place(&adjacency);
    let center = (to_i64(n / 2), to_i64(n / 2));

    positions
        .iter()
        .find(|&(_, &p)| p == center)
        .map(|(&v, _)| v)
        .expect("no vertex at the center")
}

#[must_use]
pub fn part_two(input: &str, targets: &[(u16, Point)], target_light: u16) -> Point {
    let adjacency = parse(input);
    let positions = place(&adjacency);

    let t = Transform::fit(&positions, targets);

    t.apply(positions[&target_light])
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 6;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 6);
        assert_eq!(super::part_one(&real(DAY)), 1_024);
    }

    #[test]
    fn part_two() {
        assert_eq!(
            super::part_two(
                &example(DAY, None),
                &[(1, (1, 0)), (2, (0, 2)), (3, (2, 0))],
                6
            ),
            (1, 1)
        );
        assert_eq!(
            super::part_two(
                &real(DAY),
                &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
                2_026
            ),
            (34, 52)
        );
    }
}
