//! https://adventofcode.com/2026/day/10

use std::collections::VecDeque;
use std::fmt;

const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Wall,
    Path,
    Robot,
    Shelter,
}

impl Cell {
    fn to_char(self) -> char {
        match self {
            Cell::Wall => '#',
            Cell::Path => '.',
            Cell::Robot => '@',
            Cell::Shelter => 'S',
        }
    }
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '#' => Cell::Wall,
            '.' => Cell::Path,
            '@' => Cell::Robot,
            'S' => Cell::Shelter,
            _ => panic!("Unexpected character in input: {c:?}"),
        }
    }
}

#[derive(Clone, Debug)]
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

impl Grid {
    fn neighbor(&self, idx: usize, dir: u8) -> usize {
        match dir {
            N => idx - self.width,
            E => idx + 1,
            S => idx + self.width,
            W => idx - 1,
            _ => unreachable!("not a single direction: {dir:#06b}"),
        }
    }

    fn parse(region: &str) -> Self {
        let width = region.lines().next().unwrap().len();
        let height = region.lines().count();
        let mut cells = Vec::with_capacity(width * height);
        let mut robots = vec![];
        let mut shelters = vec![];

        for (r, line) in region.lines().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                let mut cell: Cell = Cell::from(ch);

                match cell {
                    Cell::Robot => {
                        robots.push((r, c));
                        cell = Cell::Path;
                    }
                    Cell::Shelter => shelters.push((r, c)),
                    _ => {}
                }

                cells.push(cell);
            }
        }

        Grid {
            cells,
            width,
            robots,
            shelters,
        }
    }

    /// Steps from `start` to every cell, or `None` for unreachable.
    fn distances(&self, start: usize) -> Vec<Option<u64>> {
        let mut dist = vec![None; self.cells.len()];
        let mut queue = VecDeque::new();

        dist[start] = Some(0);
        queue.push_back(start);

        while let Some(idx) = queue.pop_front() {
            let d = dist[idx].unwrap();

            for dir in [N, E, S, W] {
                let next = self.neighbor(idx, dir);

                if self.cells[next] != Cell::Wall && dist[next].is_none() {
                    dist[next] = Some(d + 1);
                    queue.push_back(next);
                }
            }
        }

        dist
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Skip the padding border so output matches the examples.
        for row in self.cells.chunks(self.width) {
            for cell in row {
                write!(f, "{}", cell.to_char())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

pub fn part_one(input: &str) -> u64 {
    let grids: Vec<Grid> = input.split("\n\n").map(Grid::parse).collect();

    let mut product: u64 = 1;

    for grid in grids {
        let mut grid_sum: u64 = 0;
        for (i, (r, c)) in grid.robots.iter().enumerate() {
            let dist = grid.distances(r * grid.width + c);
            let (sr, sc) = grid.shelters[i];
            let ds = dist[sr * grid.width + sc];

            grid_sum += ds.unwrap();
        }
        product *= grid_sum;
    }
    product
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
