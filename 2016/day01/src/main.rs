//! Day 1: No Time for a Taxicab
//!
//! Re-derived from the live statement (Part One): you start at the given
//! coordinates facing North and follow a comma-separated sequence of turns —
//! either turn left (`L`) or right (`R`) 90 degrees, then walk forward the
//! given number of blocks, "ending at a new intersection" — over the city
//! street grid. Since you can only walk on the grid, the answer is the
//! shortest (Manhattan) path length to the destination. Worked examples
//! printed in the statement: `R2, L3` leaves you "2 blocks East and 3 blocks
//! North, or 5 blocks away"; `R2, R2, R2` leaves you 2 blocks due South, so 2;
//! `R5, L5, R5, R3` leaves you 12 blocks away.
//!
//! Part Two (live statement): the instructions continue on the back of the
//! Recruiting Document — "Easter Bunny HQ is actually at the first location
//! you visit twice". Locations are every position stepped onto while walking
//! (block by block, not just intersections): worked example printed in the
//! statement — "if your instructions are `R8, R4, R4, R8`, the first location
//! you visit twice is 4 blocks away, due East" — the final northward walk
//! crosses `(4, 0)`, a point passed during the initial eastward walk.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Facing directions, indexed by repeated right-turns from North.
#[derive(Clone, Copy)]
enum Facing {
    North,
    East,
    South,
    West,
}

impl Facing {
    fn unit(self) -> (i64, i64) {
        match self {
            Facing::North => (0, 1),
            Facing::East => (1, 0),
            Facing::South => (0, -1),
            Facing::West => (-1, 0),
        }
    }

    fn turned(self, left: bool) -> Facing {
        match (self, left) {
            (Facing::North, false) | (Facing::South, true) => Facing::East,
            (Facing::East, false) | (Facing::West, true) => Facing::South,
            (Facing::South, false) | (Facing::North, true) => Facing::West,
            (Facing::West, false) | (Facing::East, true) => Facing::North,
        }
    }
}

fn parse_turns(input: &str) -> Result<Vec<(bool, u64)>, String> {
    let mut turns = Vec::new();
    for token in input.split(',') {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        let (direction, steps_raw) = token
            .split_at_checked(1)
            .ok_or_else(|| format!("empty instruction token {token:?}"))?;
        let left = match direction {
            "L" => true,
            "R" => false,
            other => return Err(format!("instruction must start with L or R, got {other:?}")),
        };
        let steps = steps_raw.parse::<u64>().map_err(|err| {
            format!("block count in {token:?} is not a non-negative integer: {err}")
        })?;
        turns.push((left, steps));
    }
    Ok(turns)
}

/// Walk every instruction one block at a time, visiting each block stepped
/// onto; report the coordinate of the first position visited twice (the
/// starting position counts as visited). Returns `None` if no location is
/// ever revisited.
fn walk(mut visits: Option<&mut HashSet<(i64, i64)>>, turns: &[(bool, u64)]) -> (i64, i64, Option<(i64, i64)>) {
    let mut pos: (i64, i64) = (0, 0);
    let mut facing = Facing::North;
    let mut first_repeat = None;
    if let Some(seen) = visits.as_deref_mut() {
        seen.insert(pos);
    }
    for &(left, steps) in turns {
        facing = facing.turned(left);
        let (dx, dy) = facing.unit();
        for _ in 0..steps {
            pos.0 += dx;
            pos.1 += dy;
            if let Some(seen) = visits.as_deref_mut() {
                if !seen.insert(pos) && first_repeat.is_none() {
                    first_repeat = Some(pos);
                }
            }
        }
    }
    (pos.0, pos.1, first_repeat)
}

/// Manhattan distance from the origin to where the instructions end.
fn destination_distance(input: &str) -> Result<i64, String> {
    let turns = parse_turns(input)?;
    let (x, y, _) = walk(None, &turns);
    Ok(x.abs() + y.abs())
}

/// Distance from the origin to the first location visited twice while
/// walking the instructions block by block.
fn first_revisit_distance(input: &str) -> Result<i64, String> {
    let turns = parse_turns(input)?;
    let mut seen = HashSet::new();
    let (_, _, repeat) = walk(Some(&mut seen), &turns);
    repeat
        .map(|(x, y)| x.abs() + y.abs())
        .ok_or_else(|| "no location was ever visited twice".to_string())
}

fn load_input() -> String {
    let candidates = [
        PathBuf::from("input.txt"),
        env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .map(|dir| dir.join("input.txt"))
            .unwrap_or_default(),
    ];
    for path in &candidates {
        if let Ok(text) = fs::read_to_string(path) {
            return text;
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    let part_a = destination_distance(&input);
    let part_b = first_revisit_distance(&input);
    let (part_a, part_b) = match (part_a, part_b) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(err), _) | (_, Err(err)) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    println!("Part A (Manhattan distance from start to final destination) : {part_a}");
    println!("Part B (distance to the first location visited twice) : {part_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement example 1: "Following `R2, L3` leaves you 2 blocks East and
    /// 3 blocks North, or 5 blocks away."
    #[test]
    fn part_one_r2_l3() {
        assert_eq!(destination_distance("R2, L3").unwrap(), 5);
    }

    /// Statement example 2: "`R2, R2, R2` leaves you 2 blocks due South of
    /// your starting position, which is 2 blocks away."
    #[test]
    fn part_one_r2_r2_r2() {
        assert_eq!(destination_distance("R2, R2, R2").unwrap(), 2);
    }

    /// Statement example 3: "`R5, L5, R5, R3` leaves you 12 blocks away."
    #[test]
    fn part_one_r5_l5_r5_r3() {
        assert_eq!(destination_distance("R5, L5, R5, R3").unwrap(), 12);
    }

    /// Degenerate sanity case: zero-length movement stays put.
    #[test]
    fn part_one_zero_movement() {
        assert_eq!(destination_distance("R0, L0").unwrap(), 0);
    }

    /// Part Two worked example printed in the live statement: "if your
    /// instructions are `R8, R4, R4, R8`, the first location you visit twice
    /// is 4 blocks away, due East". The east leg crosses (1..8, 0); after
    /// South 4 and West 4, the north leg recrosses (4, 0) — 4 blocks East.
    #[test]
    fn part_two_r8_r4_r4_r8() {
        assert_eq!(first_revisit_distance("R8, R4, R4, R8").unwrap(), 4);
    }

    /// A loop that closes exactly on the start counts the origin as the
    /// first location visited twice, at distance 0.
    #[test]
    fn part_two_full_square_returns_to_start() {
        assert_eq!(first_revisit_distance("R2, R2, R2, R2").unwrap(), 0);
    }

    /// Walking without ever crossing itself reports no revisit.
    #[test]
    fn part_two_no_revisit_is_an_error() {
        assert!(first_revisit_distance("R1, L1, R1").is_err());
    }
}