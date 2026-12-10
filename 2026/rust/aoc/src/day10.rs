//! <https://adventofcode.com/2026/day/10>

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet, VecDeque};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Wall,
    Path,
    Shelter,
}

#[derive(Debug)]
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    robots: Vec<usize>,
    shelters: Vec<usize>,
}

impl Grid {
    fn parse(region: &str) -> Self {
        let width = region.lines().next().expect("region is empty").len();
        let mut cells = vec![];
        let mut robots = vec![];
        let mut shelters = vec![];

        for ch in region.lines().flat_map(str::chars) {
            let idx = cells.len();

            cells.push(match ch {
                '#' => Cell::Wall,
                '.' => Cell::Path,
                '@' => {
                    robots.push(idx);
                    Cell::Path
                }
                'S' => {
                    shelters.push(idx);
                    Cell::Shelter
                }
                _ => panic!("Unexpected character in input: {ch:?}"),
            });
        }

        assert_eq!(
            robots.len(),
            shelters.len(),
            "robots are paired with shelters by reading order"
        );

        Grid {
            cells,
            width,
            robots,
            shelters,
        }
    }

    /// Indices to cells in up, right, down, left order. Callers index by
    /// direction, so the order must stay fixed. Relies on border wall around
    /// entire grid, which the input matches.
    fn neighbors(&self, idx: usize) -> [usize; 4] {
        let w = self.width;
        [idx - w, idx + 1, idx + w, idx - 1]
    }

    /// Steps from `start` to every cell, or `None` for unreachable.
    fn distances(&self, start: usize) -> Vec<Option<u64>> {
        let mut dist = vec![None; self.cells.len()];
        let mut queue = VecDeque::from([(start, 0)]);

        dist[start] = Some(0);

        while let Some((idx, d)) = queue.pop_front() {
            for next in self.neighbors(idx) {
                if self.cells[next] != Cell::Wall && dist[next].is_none() {
                    dist[next] = Some(d + 1);
                    queue.push_back((next, d + 1));
                }
            }
        }

        dist
    }

    fn total_distance(&self) -> u64 {
        self.robots
            .iter()
            .zip(&self.shelters)
            .map(|(&robot, &shelter)| {
                self.distances(robot)[shelter].expect("robot can reach its shelter")
            })
            .sum()
    }

    /// `tables[k][cell]` is the distance from `cell` to robot `k`'s shelter.
    /// Moves are reversible, so a BFS *from* the shelter gives the distance
    /// *to* it.
    fn shelter_distances(&self) -> Vec<Vec<Option<u64>>> {
        self.shelters
            .iter()
            .map(|&shelter| self.distances(shelter))
            .collect()
    }

    /// How far is the furthest robot in a grid from its shelter?
    fn heuristic(tables: &[Vec<Option<u64>>], state: &[usize]) -> u64 {
        tables
            .iter()
            .zip(state)
            .map(|(table, &pos)| table[pos].expect("robot never leaves its shelter's compartment"))
            .max()
            .unwrap_or(0)
    }

    /// Fewest broadcast instructions that leave every robot in its own shelter
    /// at the same time.
    ///
    /// A* over joint states. One position per robot, in the same order as
    /// `shelters`. Each instruction moves every robot one step in the same
    /// direction. Robots facing a wall don't move.
    ///
    /// The heuristic (furthest robot's distance to its shelter) is consistent.
    /// One instruction moves each robot at most one step, so `h` changes by at
    /// most 1. The first pop of a state is therefore its cheapest, and a plain
    /// `visited` set is enough.
    ///
    /// # Panics
    ///
    /// If no instruction sequence can put every robot in its shelter.
    fn fewest_broadcasts(&self) -> u64 {
        let tables = self.shelter_distances();
        let h = |state: &[usize]| Self::heuristic(&tables, state);

        let start = self.robots.clone();
        let mut visited = HashSet::new();
        // `Reverse` makes the max-heap pop the smallest `f = g + h` first.
        let mut queue = BinaryHeap::from([Reverse((h(&start), 0, start))]);

        while let Some(Reverse((_, g, state))) = queue.pop() {
            if !visited.insert(state.clone()) {
                continue;
            }

            if state == self.shelters {
                return g;
            }

            for dir in 0..4 {
                let next_state: Vec<usize> = state.iter().map(|&pos| self.step(pos, dir)).collect();

                if !visited.contains(&next_state) {
                    queue.push(Reverse((g + 1 + h(&next_state), g + 1, next_state)));
                }
            }
        }

        panic!("no broadcast sequence puts every robot in its shelter")
    }

    /// Where `pos` ends up after one move in direction `dir`. Walls block movement.
    fn step(&self, pos: usize, dir: usize) -> usize {
        let target = self.neighbors(pos)[dir];

        if self.cells[target] == Cell::Wall {
            pos
        } else {
            target
        }
    }
}

fn regions(input: &str) -> impl Iterator<Item = Grid> + '_ {
    input.split("\n\n").map(Grid::parse)
}

#[must_use]
pub fn part_one(input: &str) -> u64 {
    regions(input).map(|grid| grid.total_distance()).product()
}

#[must_use]
pub fn part_two(input: &str) -> u64 {
    regions(input)
        .map(|grid| grid.fewest_broadcasts())
        .product()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 10;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 48_384);
        assert_eq!(super::part_one(&real(DAY)), 30_468_096_000);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 11_424);
        assert_eq!(super::part_two(&real(DAY)), 591_847_776);
    }
}
