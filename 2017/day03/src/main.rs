//! Day 3: Spiral Memory
//!
//! Re-derived from the live statement (Part One): an infinite 2-D grid is
//! allocated in a spiral starting at a location marked `1`, counting up while
//! spiraling outward:
//!
//! ```text
//! 17  16  15  14  13
//! 18   5   4   3  12
//! 19   6   1   2  11
//! 20   7   8   9  10
//! 21  22  23--> ...
//! ```
//!
//! Data is carried back to square `1` over the shortest (Manhattan) path.
//! Worked examples printed in the statement: square `1` is `0` steps; square
//! `12` is `3` steps (down, left, left); square `23` is only `2` steps (up
//! twice); square `1024` is `31` steps.
//!
//! Part Two (live statement): "the programs here clear the grid and then
//! store the value `1` in square `1`. Then, in the same allocation order as
//! shown above, they store the sum of the values in all adjacent squares,
//! including diagonals." Once a square is written its value does not change.
//! Worked bullets printed in the statement: square `1` starts at `1`; square
//! `2` stores `1` (only one filled neighbour); square `3` stores `2`; square
//! `4` stores `4`; square `5` stores `5`. The statement's resulting grid
//! begins
//!
//! ```text
//! 147  142  133  122   59
//! 304    5    4    2   57
//! 330   10    1    1   54
//! 351   11   23   25   26
//! 362  747  806--> ...
//! ```
//!
//! The answer is the first value written that is larger than the puzzle
//! input.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Directions cycled by the spiral segments (index = segment number mod 4):
/// right, up, left, down. In this frame `+y` is "up"; Manhattan distance is
/// invariant under rotation/reflection, so any consistent outward spiral
/// yields the same step counts.
const DIRS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The 8 neighbour offsets used by the Part Two accumulation.
const NEIGHBOURS: [(i64, i64); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// Parse the puzzle input: a single positive integer (squares are numbered
/// from 1, so `0` and non-numeric tokens are rejected).
fn parse_input_number(input: &str) -> Option<u64> {
    let t = input.trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<u64>().ok().filter(|&n| n >= 1)
}

/// Steps required to carry the data from the square labelled `n` back to the
/// access port at square `1` (Part One). `n == 1` is 0 steps; `n < 1` is an
/// invalid label.
fn steps_to_port(n: u64) -> Option<u64> {
    if n < 1 {
        return None;
    }
    if n == 1 {
        return Some(0);
    }
    let mut x: i64 = 0;
    let mut y: i64 = 0;
    let mut value: u64 = 1;
    let mut seg: usize = 0;
    while value < n {
        let len = (seg / 2 + 1) as u64;
        let (dx, dy) = DIRS[seg % 4];
        for _ in 0..len {
            x += dx;
            y += dy;
            value += 1;
            if value == n {
                return Some((x.abs() + y.abs()) as u64);
            }
        }
        seg += 1;
    }
    Some((x.abs() + y.abs()) as u64)
}

/// The first value written into the spiral that is strictly larger than
/// `limit` (Part Two). Allocation starts at `1` in the centre; each later
/// square stores the sum of its eight already-allocated neighbours.
fn first_value_larger_than(limit: u64) -> Option<u64> {
    let mut grid: HashMap<(i64, i64), u64> = HashMap::new();
    let mut x: i64 = 0;
    let mut y: i64 = 0;
    grid.insert((0, 0), 1);
    let mut seg: usize = 0;
    loop {
        let len = (seg / 2 + 1) as u64;
        let (dx, dy) = DIRS[seg % 4];
        for _ in 0..len {
            x += dx;
            y += dy;
            let mut sum: u64 = 0;
            for &(nx, ny) in &NEIGHBOURS {
                if let Some(&v) = grid.get(&(x + nx, y + ny)) {
                    sum += v;
                }
            }
            if sum > limit {
                return Some(sum);
            }
            grid.insert((x, y), sum);
        }
        seg += 1;
    }
}

fn load_input() -> String {
    let mut candidates = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join("input.txt"));
    }
    if let Ok(manifest) = env::var("CARGO_MANIFEST_DIR") {
        candidates.push(PathBuf::from(manifest).join("input.txt"));
    }
    for path in candidates {
        if path.is_file() {
            return fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("could not read {}: {}", path.display(), e);
                process::exit(1);
            });
        }
    }
    eprintln!("input.txt not found");
    process::exit(1);
}

fn main() {
    let input = load_input();
    let n =
        parse_input_number(&input).expect("puzzle input must be a single positive integer");
    println!(
        "Part A (steps to carry data to the access port) : {}",
        steps_to_port(n).expect("invalid square label")
    );
    println!(
        "Part B (first value written above the input) : {}",
        first_value_larger_than(n).expect("no value ever exceeds the input")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // Vectors exactly as printed in the live Part One statement.
    #[test]
    fn part_one_statement_examples() {
        assert_eq!(steps_to_port(1), Some(0));
        assert_eq!(steps_to_port(12), Some(3));
        assert_eq!(steps_to_port(23), Some(2));
        assert_eq!(steps_to_port(1024), Some(31));
    }

    #[test]
    fn part_one_rejects_zero_and_below() {
        assert_eq!(steps_to_port(0), None);
    }

    // Vectors re-derived verbatim from the live Part Two statement: the five
    // example bullets (squares 1–5 store 1, 1, 2, 4, 5 — recovered as the
    // "first value written above" thresholds) plus cells read off the
    // statement's printed value grid: above 146 is 147 (the ring corner) and
    // above 805 is 806 (the last square in the printed fragment).
    #[test]
    fn part_two_statement_examples() {
        assert_eq!(first_value_larger_than(0), Some(1)); // square 1 stores 1
        assert_eq!(first_value_larger_than(1), Some(2)); // sq 2 stores 1; sq 3 stores 2
        assert_eq!(first_value_larger_than(2), Some(4)); // square 4 stores 4
        assert_eq!(first_value_larger_than(4), Some(5)); // square 5 stores 5
        assert_eq!(first_value_larger_than(9), Some(10));
        assert_eq!(first_value_larger_than(25), Some(26));
        assert_eq!(first_value_larger_than(146), Some(147));
        assert_eq!(first_value_larger_than(805), Some(806));
    }

    // Real puzzle input, pinned as served live (single bare integer).
    #[test]
    fn real_input_anchors() {
        let raw = fs::read_to_string("input.txt").expect("input.txt next to the crate");
        assert_eq!(raw.trim(), "289326");
        assert_eq!(parse_input_number(&raw), Some(289326));
        assert_eq!(steps_to_port(289326), Some(419));
        assert_eq!(first_value_larger_than(289326), Some(295229));
    }

    #[test]
    fn parser_rejects_bad_input() {
        assert_eq!(parse_input_number(""), None);
        assert_eq!(parse_input_number("   "), None);
        assert_eq!(parse_input_number("0"), None);
        assert_eq!(parse_input_number("-1"), None);
        assert_eq!(parse_input_number("12 x"), None);
    }
}