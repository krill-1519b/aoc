//! AoC 2016 Day 18: Like a Rogue.
//!
//! A room of tiles, `.` = safe and `^` = trap, is given as its first row.
//! Every later row is derived from the one above it: each new tile looks at
//! the same position plus its immediate left and right neighbours in the
//! previous row (either edge counts as an imaginary safe tile). The live
//! statement lists exactly four situations that make a new tile a trap —
//! left+center trapped with right safe, center+right trapped with left
//! safe, only left trapped, or only right trapped — and every other
//! neighbourhood yields a safe tile. Part One asks for the number of safe
//! tiles across 40 rows total; Part Two repeats the same expansion to the
//! far larger row count from the live statement.

use std::env;
use std::fs;

/// Derive the next row from the current one. A trap at position `i` happens
/// exactly for the four listed (left, center, right) patterns, all read off
/// the LIVE statement: 110, 011, 100, 001. Off-edge neighbours are safe.
fn next_row(row: &[bool]) -> Vec<bool> {
    let n = row.len();
    (0..n)
        .map(|i| {
            let l = if i > 0 { row[i - 1] } else { false };
            let c = row[i];
            let r = if i + 1 < n { row[i + 1] } else { false };
            (l && c && !r) || (!l && c && r) || (l && !c && !r) || (!l && !c && r)
        })
        .collect()
}

/// Expand the starting row until `total_rows` rows have been produced
/// (the input row counts as the first) and sum the safe tiles over all of
/// them.
fn safe_tiles(input: &str, total_rows: usize) -> u64 {
    let mut row: Vec<bool> = input.bytes().map(|b| b == b'^').collect();
    let mut total = row.iter().filter(|&&t| !t).count() as u64;
    for _ in 1..total_rows {
        row = next_row(&row);
        total += row.iter().filter(|&&t| !t).count() as u64;
    }
    total
}

fn load_input() -> String {
    let candidates = [
        env::current_dir().ok(),
        option_env!("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from),
    ]
    .into_iter()
    .flatten();
    for base in candidates {
        let path = base.join("input.txt");
        if let Ok(txt) = fs::read_to_string(&path) {
            return txt.trim_end().to_string();
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn main() {
    let input = load_input();

    // Part One (live statement): "Starting with the map in your puzzle
    // input, in a total of 40 rows (including the starting row), how many
    // safe tiles are there?"
    println!(
        "Part A (safe tiles in 40 rows) : {}",
        safe_tiles(&input, 40)
    );

    // Part Two (live statement): "How many safe tiles are there in a total
    // of 400000 rows?"
    println!(
        "Part B (safe tiles in 400000 rows) : {}",
        safe_tiles(&input, 400_000)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(input: &str, count: usize) -> Vec<Vec<bool>> {
        let mut row: Vec<bool> = input.bytes().map(|b| b == b'^').collect();
        let mut out = vec![row.clone()];
        while out.len() < count {
            row = next_row(&row);
            out.push(row.clone());
        }
        out
    }

    /// Live statement worked example: "..^^." develops into ".^^^^" and
    /// then "^^..^".
    #[test]
    fn small_example_successor_rows() {
        let r = rows("..^^.", 3);
        assert_eq!(&r[1], &vec![false, true, true, true, true]);
        assert_eq!(&r[2], &vec![true, true, false, false, true]);
    }

    /// Live statement: ten rows built from ".^^.^.^^^^" contain exactly 38
    /// safe tiles.
    #[test]
    fn statement_ten_row_example_safe_tiles() {
        assert_eq!(safe_tiles(".^^.^.^^^^", 10), 38);
    }
}