//! <https://adventofcode.com/2026/day/12>

use crate::common::lines;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Name of the top-level room whose left-to-right cost is the answer.
const ROOT: char = 'T';

// How many times the recursive layout is expanded after the mundane level.
const DEPTH: usize = 8;

const L: usize = 0;
const R: usize = 1;
const U: usize = 2;
const D: usize = 3;

/// (row, col) offset for stepping through grid.
const DELTA: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

const FREE: Table = [[Some(0); 4]; 4];

/// table[enter][exit] = cost between two door sides, `None` if unreachable.
type Table = [[Option<u64>; 4]; 4];

/// Every cell of a room: `None` = wall, `Some(table)` = passable with that table.
type Cells = Vec<Vec<Option<Table>>>;

// A door in a room: (row, col, side).
type Node = (usize, usize, usize);

/// A room's two layouts, both N by N.
struct Room {
    /// Recursive mode, each cell names another room.
    recursive: Vec<Vec<char>>,
    /// Mundane mode: `true` = open (`.`), `false` = wall (`#`).
    mundane: Vec<Vec<bool>>,
}

impl Room {
    /// Level 0: every open cell is free to cross.
    fn mundane_cells(&self) -> Cells {
        self.mundane
            .iter()
            .map(|row| row.iter().map(|&open| open.then_some(FREE)).collect())
            .collect()
    }

    /// Level k+1: each cell is a sub-room, found in level k's tables.
    fn recursive_cells(&self, tables: &HashMap<char, Table>) -> Cells {
        self.recursive
            .iter()
            .map(|row| row.iter().map(|ch| Some(tables[ch])).collect())
            .collect()
    }
}

fn build_tables(
    rooms: &HashMap<char, Room>,
    cells_for: impl Fn(&Room) -> Cells,
) -> HashMap<char, Table> {
    rooms
        .iter()
        .map(|(&name, room)| (name, table_for(&cells_for(room))))
        .collect()
}

fn opposite(side: usize) -> usize {
    side ^ 1 // L<->R, U<->D
}

/// Middle cell of a side, as (row, col).
fn door_cell(n: usize, side: usize) -> (usize, usize) {
    let mid = n / 2;

    match side {
        L => (mid, 0),
        R => (mid, n - 1),
        U => (0, mid),
        D => (n - 1, mid),
        _ => unreachable!(),
    }
}

/// Shortest cost from the `enter` door of this room to reach each of its other doors.
fn collapse(cells: &Cells, enter: usize) -> [Option<u64>; 4] {
    let n = cells.len();
    let mut dist: HashMap<Node, u64> = HashMap::new();
    let mut heap = BinaryHeap::new();

    let (r0, c0) = door_cell(n, enter);
    let start: Node = (r0, c0, enter);
    dist.insert(start, 0);
    heap.push(Reverse((0u64, start)));

    while let Some(Reverse((cost, node))) = heap.pop() {
        if cost > dist[&node] {
            continue; // stale heap entry
        }

        let (r, c, side) = node;

        // Record `next` if reaching it costs less than anything seen so far.
        let mut relax = |next: Node, extra: u64| {
            let total = cost + extra;

            if dist.get(&next).is_none_or(|&best| total < best) {
                dist.insert(next, total);
                heap.push(Reverse((total, next)));
            }
        };

        // 1. Step through the door into the neighboring cell, if it exists, and isn't a wall.
        let (dr, dc) = DELTA[side];
        let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));

        if cells
            .get(nr)
            .and_then(|row| row.get(nc))
            .is_some_and(Option::is_some)
        {
            relax((nr, nc, opposite(side)), 1);
        }

        // 2. Walk inside this cell from this door to each of its other doors.
        let table = cells[r][c].as_ref().unwrap();

        for (exit, cost_to_exit) in table[side].iter().enumerate() {
            if let Some(w) = *cost_to_exit {
                relax((r, c, exit), w);
            }
        }
    }

    // Report only the room's own doors, excluding the one we entered through.
    let mut out = [None; 4];

    for exit in (0..4).filter(|&e| e != enter) {
        let (r, c) = door_cell(n, exit);
        out[exit] = dist.get(&(r, c, exit)).copied();
    }

    out
}

fn table_for(cells: &Cells) -> Table {
    let mut table = [[None; 4]; 4];

    for (enter, row) in table.iter_mut().enumerate() {
        *row = collapse(cells, enter);
    }

    table
}

fn parse(input: &str) -> HashMap<char, Room> {
    input
        .split("Room \"")
        .skip(1) // text before first header
        .map(|chunk| {
            let ls = lines(chunk); // header line, then N recursive rows, then N mundane rows
            let name = ls[0].chars().next().unwrap();
            let grid = &ls[1..];
            let n = grid[0].len();

            let recursive = grid[..n].iter().map(|l| l.chars().collect()).collect();
            let mundane = grid[n..2 * n]
                .iter()
                .map(|l| l.chars().map(|c| c == '.').collect())
                .collect();

            (name, Room { recursive, mundane })
        })
        .collect()
}

/// # Panics
///
/// If the input has no `T` room, or its left door can't reach its right door.
#[must_use]
pub fn part_one(input: &str) -> u64 {
    let rooms = parse(input);

    let mut tables = build_tables(&rooms, Room::mundane_cells);

    for _ in 0..=DEPTH {
        tables = build_tables(&rooms, |room| room.recursive_cells(&tables));
    }

    tables[&ROOT][L][R].unwrap()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 12;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 19_472_200);
        assert_eq!(super::part_one(&real(DAY)), 992_837_375_367_356);
    }
}
