//! https://adventofcode.com/2026/day/9

use std::fmt;

enum Connectable {
    Yes,
    No,
    Unknown,
}

const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;
const SHAPE_CHARS: [(u8, char, u64); 6] = [
    (N | S, '|', 2),
    (E | W, '-', 3),
    (E | S, 'F', 5),
    (S | W, '7', 7),
    (N | E, 'L', 11),
    (N | W, 'J', 13),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Wall,
    Damaged,
    Trace(u8),
}

impl Cell {
    fn to_char(self) -> char {
        match self {
            Cell::Wall => '#',
            Cell::Damaged => '.',
            Cell::Trace(mask) => SHAPE_CHARS
                .iter()
                .find(|(m, _, _)| *m == mask)
                .map_or('?', |(_, c, _)| *c),
        }
    }

    fn base_cost(self) -> u64 {
        match self {
            Cell::Trace(mask) => SHAPE_CHARS
                .iter()
                .find(|(m, _, _)| *m == mask)
                .map_or(0, |(_, _, c)| *c) as u64,
            _ => 0,
        }
    }
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '#' => Cell::Wall,
            '.' => Cell::Damaged,
            'F' => Cell::Trace(E | S),
            '7' => Cell::Trace(S | W),
            'J' => Cell::Trace(N | W),
            'L' => Cell::Trace(N | E),
            '|' => Cell::Trace(N | S),
            '-' => Cell::Trace(E | W),
            _ => panic!("Unexpected character in input: {c:?}"),
        }
    }
}

#[derive(Debug)]
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
}

impl Grid {
    /// Only call on interior cells, the border guarantees all 4 neighbors exist.
    fn neighbor(&self, idx: usize, dir: u8) -> usize {
        match dir {
            N => idx - self.width,
            E => idx + 1,
            S => idx + self.width,
            W => idx - 1,
            _ => unreachable!("not a single direction: {dir:#06b}"),
        }
    }

    fn edge(&self, idx: usize, dir: u8) -> Connectable {
        let neighbor_idx = self.neighbor(idx, dir);
        let neighbor_cell = self.cells[neighbor_idx];

        match neighbor_cell {
            Cell::Wall => Connectable::No,
            Cell::Damaged => Connectable::Unknown,
            Cell::Trace(mask) => {
                if mask & opposite(dir) != 0 {
                    Connectable::Yes
                } else {
                    Connectable::No
                }
            }
        }
    }

    fn deduce(&self, idx: usize) -> Option<u8> {
        let mut yes = 0;
        let mut no = 0;

        for dir in [N, E, S, W] {
            match self.edge(idx, dir) {
                Connectable::Yes => yes |= dir,
                Connectable::No => no |= dir,
                Connectable::Unknown => {}
            }
        }

        if yes.count_ones() == 2 {
            return Some(yes);
        }

        if no.count_ones() == 2 {
            return Some(!no & 0b1111);
        }

        None
    }

    fn propagate(&mut self) -> &mut Self {
        loop {
            let mut changed = false;

            for idx in 0..self.cells.len() {
                let Cell::Damaged = self.cells[idx] else {
                    continue;
                };
                let Some(mask) = self.deduce(idx) else {
                    continue;
                };

                self.cells[idx] = Cell::Trace(mask);
                changed = true;
            }

            if !changed {
                break;
            }
        }

        self
    }

    fn position_factor(&self, idx: usize) -> u64 {
        let row = idx / self.width - 1;
        let col = idx % self.width - 1;

        (1 + row + 1000 * col) as u64
    }

    fn sum_position_factors(&self) -> u64 {
        self.cells
            .iter()
            .enumerate()
            .filter_map(|(idx, cell)| match cell {
                Cell::Trace(_) => Some(self.position_factor(idx) * cell.base_cost()),
                _ => None,
            })
            .sum()
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Skip the padding border so output matches the examples.
        for row in self.cells.chunks(self.width).skip(1).take(self.height - 2) {
            for cell in &row[1..self.width - 1] {
                write!(f, "{}", cell.to_char())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn parse(input: &str) -> Grid {
    // putting a border of # around the grid makes it easier to handle edge cases
    let width = input.lines().next().unwrap().len() + 2;
    let height = input.lines().count() + 2;
    let mut cells = Vec::with_capacity(width * height);

    cells.extend(std::iter::repeat_n(Cell::Wall, width));
    for line in input.lines() {
        cells.push(Cell::Wall);
        cells.extend(line.chars().map(Cell::from));
        cells.push(Cell::Wall);
    }
    cells.extend(std::iter::repeat_n(Cell::Wall, width));

    Grid {
        cells,
        width,
        height,
    }
}

fn opposite(dir: u8) -> u8 {
    match dir {
        N => S,
        E => W,
        S => N,
        W => E,
        _ => unreachable!("not a single direction: {dir:#06b}"),
    }
}

pub fn part_one(input: &str) -> u64 {
    parse(input).propagate().sum_position_factors()
}

pub fn part_two(_input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 9;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 290521);
        assert_eq!(super::part_one(&example(DAY, 2)), 50104);
        assert_eq!(super::part_one(&example(DAY, 3)), 1853455);
        assert_eq!(super::part_one(&real(DAY)), 8008943636);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 662985);
        assert_eq!(super::part_two(&example(DAY, 2)), 50104);
        assert_eq!(super::part_two(&example(DAY, 3)), 2663193);
        assert_eq!(super::part_two(&real(DAY)), 0);
    }
}
