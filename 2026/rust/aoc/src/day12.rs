//! <https://adventofcode.com/2026/day/12>

use crate::common::lines;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

const L: usize = 0;
const R: usize = 1;
const U: usize = 2;
const D: usize = 3;

/// (row, col) offset for stepping through grid.
const DELTA: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

/// table[enter][exit] = cost between two door sides, `None` if unreachable.
type Table = [[Option<u64>; 4]; 4];

/// Every cell of a room: `None` = wall, `Some(table)` = passable with that table.
type Cells = Vec<Vec<Option<Table>>>;

/// A room's two layouts, both NxN.
struct Room {
    /// Recursive mode, each cell names another room.
    rec: Vec<Vec<char>>,
    /// Mundane mode: `true` = open (`.`), `false` = wall (`#`).
    mun: Vec<Vec<bool>>,
}

const FREE: Table = [[Some(0); 4]; 4];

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
    let mut dist: HashMap<(usize, usize, usize), u64> = HashMap::new();
    let mut heap = BinaryHeap::new();

    let (r0, c0) = door_cell(n, enter);
    dist.insert((r0, c0, enter), 0);
    heap.push(Reverse((0u64, r0, c0, enter)));

    while let Some(Reverse((cost, r, c, side))) = heap.pop() {
        if cost > dist[&(r, c, side)] {
            continue; // stale heap entry
        }

        // Candidate moves from this door: (next node, extra cost).
        let mut moves: Vec<((usize, usize, usize), u64)> = Vec::new();

        // 1. Step through the door into the neighboring cell, if it exists, and isn't a wall.
        let (dr, dc) = DELTA[side];
        let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));

        if cells
            .get(nr)
            .and_then(|row| row.get(nc))
            .is_some_and(Option::is_some)
        {
            moves.push(((nr, nc, opposite(side)), 1));
        }

        // 2. Walk inside this cell from this door to each of its other doors.
        let table = cells[r][c].as_ref().unwrap();

        for exit in 0..4 {
            if let Some(w) = table[side][exit] {
                moves.push(((r, c, exit), w));
            }
        }

        for (node, extra) in moves {
            let next = cost + extra;

            if dist.get(&node).is_none_or(|&best| next < best) {
                dist.insert(node, next);
                heap.push(Reverse((next, node.0, node.1, node.2)));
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

    for enter in 0..4 {
        table[enter] = collapse(cells, enter);
    }

    table
}

fn parse(input: &str) -> HashMap<char, Room> {
    input
        .split("Room \"")
        .skip(1) // text before first header
        .map(|chunk| {
            let ls = lines(chunk); // header line, then N rec rows, then N mun rows
            let name = ls[0].chars().next().unwrap();
            let grid = &ls[1..];
            let n = grid[0].len();

            let rec = grid[..n].iter().map(|l| l.chars().collect()).collect();
            let mun = grid[n..2 * n]
                .iter()
                .map(|l| l.chars().map(|c| c == '.').collect())
                .collect();

            (name, Room { rec, mun })
        })
        .collect()
}

#[must_use]
pub fn part_one(input: &str) -> u64 {
    let rooms = parse(input);

    // Level 0: Mundane layouts. Every open cell uses the free table.
    let mut tables: HashMap<char, Table> = rooms
        .iter()
        .map(|(&name, room)| {
            let cells: Cells = room
                .mun
                .iter()
                .map(|row| row.iter().map(|&open| open.then_some(FREE)).collect())
                .collect();

            (name, table_for(&cells))
        })
        .collect();

    // Levels 1..=9: Each cell is a sub-room, looked up in the previous level.
    for _ in 0..9 {
        tables = rooms
            .iter()
            .map(|(&name, room)| {
                let cells: Cells = room
                    .rec
                    .iter()
                    .map(|row| row.iter().map(|ch| Some(tables[ch])).collect())
                    .collect();

                (name, table_for(&cells))
            })
            .collect();
    }

    tables[&'T'][L][R].unwrap()
}

// #[must_use]
// pub fn part_two(_input: &str) -> u64 {
//     todo!()
// }

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 12;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 19_472_200);
        assert_eq!(super::part_one(&real(DAY)), 992_837_375_367_356);
    }

    // #[test]
    // fn part_two() {
    //     assert_eq!(super::part_two(&example(DAY, None)), 0);
    //     assert_eq!(super::part_two(&real(DAY)), 0);
    // }
}
