//! https://adventofcode.com/2026/day/10

use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Wall,
    Path,
    Shelter,
}

#[derive(Clone, Debug)]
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

    /// Relies on border wall around entire grid, which the input matches.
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
}

pub fn part_one(input: &str) -> u64 {
    input
        .split("\n\n")
        .map(Grid::parse)
        .map(|grid| grid.total_distance())
        .product()
}

pub fn part_two(_input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 10;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 48384);
        assert_eq!(super::part_one(&real(DAY)), 30468096000);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 0);
        assert_eq!(super::part_two(&real(DAY)), 0);
    }
}
