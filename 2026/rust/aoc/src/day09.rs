//! <https://adventofcode.com/2026/day/9>

use std::fmt;

enum Connectable {
    Yes,
    No,
    Unknown,
}

enum Deduction {
    Forced(u8),
    Open,
    Contradiction,
}

enum Walk {
    Open,
    Closed(usize),
}

const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

const SHAPES: [(u8, char, u64); 6] = [
    (N | S, '|', 2),
    (E | W, '-', 3),
    (E | S, 'F', 5),
    (S | W, '7', 7),
    (N | E, 'L', 11),
    (N | W, 'J', 13),
];

/// (symbol, base cost) for a direction mask, if it's a valid shape.
fn shape(dirs: u8) -> Option<(char, u64)> {
    SHAPES
        .into_iter()
        .find(|&(d, _, _)| d == dirs)
        .map(|(_, symbol, cost)| (symbol, cost))
}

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
            Cell::Trace(dirs) => shape(dirs).map_or('?', |(symbol, _)| symbol),
        }
    }

    fn base_cost(self) -> Option<u64> {
        match self {
            Cell::Trace(dirs) => Some(shape(dirs).expect("valid trace shape").1),
            _ => None,
        }
    }
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '#' => Cell::Wall,
            '.' => Cell::Damaged,
            _ => SHAPES
                .into_iter()
                .find_map(|(dirs, symbol, _)| (symbol == c).then_some(Cell::Trace(dirs)))
                .unwrap_or_else(|| panic!("Unexpected character in input: {c:?}")),
        }
    }
}

#[derive(Clone, Debug)]
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
    loop_len: usize, // number of non-Wall cells/length of final loop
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
        match self.cells[self.neighbor(idx, dir)] {
            Cell::Damaged => Connectable::Unknown,
            Cell::Trace(dirs) if dirs & opposite(dir) != 0 => Connectable::Yes,
            Cell::Wall | Cell::Trace(_) => Connectable::No,
        }
    }

    /// (must connect, must not connect) for the cell at `idx`
    fn constraints(&self, idx: usize) -> (u8, u8) {
        let mut yes = 0;
        let mut no = 0;

        for dir in [N, E, S, W] {
            match self.edge(idx, dir) {
                Connectable::Yes => yes |= dir,
                Connectable::No => no |= dir,
                Connectable::Unknown => {}
            }
        }

        (yes, no)
    }

    /// Every shape the cell at `idx` could be, given the constraints of its neighbors.
    fn candidates(&self, idx: usize) -> impl Iterator<Item = u8> + use<> {
        let (yes, no) = self.constraints(idx);

        SHAPES
            .into_iter()
            .map(|(shape, _, _)| shape)
            .filter(move |shape| shape & yes == yes && shape & no == 0)
    }

    fn deduce(&self, idx: usize) -> Deduction {
        let mut candidates = self.candidates(idx);

        match (candidates.next(), candidates.next()) {
            (None, _) => Deduction::Contradiction,
            (Some(shape), None) => Deduction::Forced(shape),
            (Some(_), Some(_)) => Deduction::Open,
        }
    }

    /// Part 1: deduce everything that's forced, starting from every cell.
    fn propagate_all(self) -> Option<Self> {
        let seeds = (0..self.cells.len()).collect();
        self.propagate(seeds).map(|(grid, _)| grid)
    }

    /// Part 2: fill in every damaged trace so the board forms one closed loop.
    fn solve(self) -> Option<Self> {
        let all: Vec<usize> = (0..self.cells.len()).collect();
        self.search(all.clone(), all)
    }

    fn propagate(mut self, seeds: Vec<usize>) -> Option<(Self, Vec<usize>)> {
        let mut stack = seeds;
        let mut forced = vec![];

        while let Some(idx) = stack.pop() {
            if self.cells[idx] != Cell::Damaged {
                continue;
            }

            match self.deduce(idx) {
                Deduction::Forced(shape) => {
                    self.cells[idx] = Cell::Trace(shape);
                    forced.push(idx);
                    for dir in [N, E, S, W] {
                        stack.push(self.neighbor(idx, dir));
                    }
                }
                Deduction::Open => {}
                Deduction::Contradiction => return None,
            }
        }

        Some((self, forced))
    }

    fn walk(&self, start: usize, mut dir: u8, visited: &mut [bool]) -> Walk {
        // `dir` must be one of start's two directions
        visited[start] = true;
        let mut idx = start;
        let mut len = 1;

        loop {
            idx = self.neighbor(idx, dir);

            if idx == start {
                return Walk::Closed(len);
            }

            match self.cells[idx] {
                Cell::Damaged => return Walk::Open,
                Cell::Trace(dirs) => {
                    visited[idx] = true;
                    len += 1;
                    dir = dirs & !opposite(dir);
                }
                Cell::Wall => unreachable!(),
            }
        }
    }

    fn has_premature_loop(&self, starts: Vec<usize>) -> bool {
        let mut visited = vec![false; self.cells.len()];

        for idx in starts {
            if visited[idx] {
                continue;
            }

            let Cell::Trace(dirs) = self.cells[idx] else {
                continue;
            };

            let first = dirs & dirs.wrapping_neg();
            let second = dirs ^ first;

            match self.walk(idx, first, &mut visited) {
                Walk::Closed(len) if len < self.loop_len => return true,
                Walk::Closed(_) => {}
                Walk::Open => {
                    self.walk(idx, second, &mut visited);
                }
            }
        }

        false
    }

    fn position_factor(&self, idx: usize) -> u64 {
        let row = idx / self.width - 1;
        let col = idx % self.width - 1;

        (1 + row + 1000 * col) as u64
    }

    fn printing_time(&self) -> u64 {
        self.cells
            .iter()
            .enumerate()
            .filter_map(|(idx, cell)| Some(cell.base_cost()? * self.position_factor(idx)))
            .sum()
    }

    fn parse(input: &str) -> Self {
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

        let loop_len = cells.iter().filter(|&&cell| cell != Cell::Wall).count();

        Grid {
            cells,
            width,
            height,
            loop_len,
        }
    }

    fn search(self, seeds: Vec<usize>, mut loop_starts: Vec<usize>) -> Option<Self> {
        let (grid, forced) = self.propagate(seeds)?;

        loop_starts.extend(forced);

        if grid.has_premature_loop(loop_starts) {
            return None;
        }

        let damaged = grid.cells.iter().position(|&cell| cell == Cell::Damaged);

        let Some(idx) = damaged else {
            // nothing left to guess, no premature loop, it's one closed loop
            return Some(grid);
        };

        grid.candidates(idx).find_map(|shape| {
            let mut next = grid.clone();
            next.cells[idx] = Cell::Trace(shape);

            let seeds = [N, E, S, W].map(|dir| next.neighbor(idx, dir)).to_vec();
            next.search(seeds, vec![idx])
        })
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

fn opposite(dir: u8) -> u8 {
    match dir {
        N => S,
        E => W,
        S => N,
        W => E,
        _ => unreachable!("not a single direction: {dir:#06b}"),
    }
}

/// # Panics
///
/// If the input's constraints contradict each other.
#[must_use]
pub fn part_one(input: &str) -> u64 {
    Grid::parse(input)
        .propagate_all()
        .expect("input is consistent")
        .printing_time()
}

/// # Panics
///
/// If no single closed loop fits the input.
#[must_use]
pub fn part_two(input: &str) -> u64 {
    Grid::parse(input)
        .solve()
        .expect("input has a solution")
        .printing_time()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 9;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 290_521);
        assert_eq!(super::part_one(&example(DAY, 2)), 50_104);
        assert_eq!(super::part_one(&example(DAY, 3)), 1_853_455);
        assert_eq!(super::part_one(&real(DAY)), 8_008_943_636);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 662_985);
        assert_eq!(super::part_two(&example(DAY, 2)), 50_104);
        assert_eq!(super::part_two(&example(DAY, 3)), 2_663_193);
        assert_eq!(super::part_two(&real(DAY)), 8_781_517_763);
    }
}
