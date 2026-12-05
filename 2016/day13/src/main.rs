//! AoC 2016 Day 13: A Maze of Twisty Little Cubicles.
//!
//! The maze occupies non-negative coordinates `(x, y)`, growing infinitely
//! toward positive axes (negative values are outside the building). A cell is
//! a wall when `x*x + 3*x + 2*x*y + y + y*y + favorite` has an odd number of
//! set bits; even popcount means open space. You start in the waiting area at
//! `1,1` and move one step up/down/left/right, never diagonally.

use std::collections::{HashMap, VecDeque};
use std::env;
use std::fs;

fn parse_fav(text: &str) -> u64 {
    text.trim().parse().expect("office designer's favorite number")
}

/// Whether coordinate `(x, y)` is open for the given favorite number.
fn is_open(x: u64, y: u64, fav: u64) -> bool {
    let v = x * x + 3 * x + 2 * x * y + y + y * y + fav;
    v.count_ones() % 2 == 0
}

/// Breadth-first search from the waiting area `(1, 1)` over open cells,
/// expanding at most `max_steps` deep. Returns every reached cell with its
/// fewest-step distance from the start.
fn reachable(fav: u64, max_steps: u64) -> HashMap<(u64, u64), u64> {
    let mut dist: HashMap<(u64, u64), u64> = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert((1, 1), 0);
    queue.push_back((1, 1));
    while let Some((x, y)) = queue.pop_front() {
        let d = dist[&(x, y)];
        if d == max_steps {
            continue;
        }
        for (nx, ny) in [
            (x.saturating_sub(1), y),
            (x.saturating_add(1), y),
            (x, y.saturating_sub(1)),
            (x, y.saturating_add(1)),
        ] {
            if !dist.contains_key(&(nx, ny)) && is_open(nx, ny, fav) {
                dist.insert((nx, ny), d + 1);
                queue.push_back((nx, ny));
            }
        }
    }
    dist
}

/// Fewest steps from the waiting area `(1, 1)` to `(tx, ty)`, or `None` if
/// the target is walled off forever.
fn shortest_steps(fav: u64, tx: u64, ty: u64) -> Option<u64> {
    if (tx, ty) == (1, 1) {
        return Some(0);
    }
    let mut dist: HashMap<(u64, u64), u64> = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert((1, 1), 0);
    queue.push_back((1, 1));
    while let Some((x, y)) = queue.pop_front() {
        let d = dist[&(x, y)];
        for (nx, ny) in [
            (x.saturating_sub(1), y),
            (x.saturating_add(1), y),
            (x, y.saturating_sub(1)),
            (x, y.saturating_add(1)),
        ] {
            if !dist.contains_key(&(nx, ny)) && is_open(nx, ny, fav) {
                if (nx, ny) == (tx, ty) {
                    return Some(d + 1);
                }
                dist.insert((nx, ny), d + 1);
                queue.push_back((nx, ny));
            }
        }
    }
    None
}

/// Number of distinct rooms reachable within at most `moves` steps of the
/// waiting area (the start itself counts as room number one).
fn rooms_within(fav: u64, moves: u64) -> usize {
    reachable(fav, moves).len()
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
            return txt;
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn main() {
    let raw = load_input();
    let fav = parse_fav(&raw);

    // Part One (live statement): "What is the fewest number of steps required
    // for you to reach 31,39?"
    println!(
        "Part A (fewest steps from 1,1 to 31,39) : {}",
        shortest_steps(fav, 31, 39).expect("target is reachable")
    );

    // Part Two (confirmed by the live statement after Part One): "How many
    // locations (distinct x,y coordinates, including your starting location)
    // can you reach in at most 50 steps?"
    println!(
        "Part B (locations reachable within at most 50 steps) : {}",
        rooms_within(fav, 50)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Corner of the building for favorite number 10, verbatim from the live
    /// puzzle statement (`#` = wall, `.` = open). Covers the whole 10x7 block.
    const GRID: [&str; 7] = [
        ".#.####.##",
        "..#..#...#",
        "#....##...",
        "###.#.###.",
        ".##..#..#.",
        "..##....#.",
        "#...##.###",
    ];

    #[test]
    fn statement_grid_matches_popcount_rule() {
        for (y, row) in GRID.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                let open = is_open(x as u64, y as u64, 10);
                assert_eq!(open, ch == '.', "cell ({x},{y}) mismatched");
            }
        }
    }

    /// Live statement: reaching `7,4` takes a minimum of 11 steps starting
    /// from `1,1` (favorite number 10).
    #[test]
    fn statement_route_to_7_4_takes_11_steps() {
        assert_eq!(shortest_steps(10, 7, 4), Some(11));
    }

    /// The waiting area itself is reached in zero steps.
    #[test]
    fn start_needs_no_steps() {
        assert_eq!(shortest_steps(10, 1, 1), Some(0));
    }

    /// Walls are never entered by the search: favorites-10 rows 0 contain
    /// walls at x=1,3..6,8,9 (see GRID), none of which may appear as reached.
    #[test]
    fn walls_are_never_entered() {
        let reached = reachable(10, 11);
        for x in [1u64, 3, 4, 5, 6, 8, 9] {
            assert!(!reached.contains_key(&(x, 0)), "wall ({x},0) was entered");
        }
        // (0,0) is open and reachable; (2,0) is open too yet sealed in by
        // walls at (1,0), (3,0) and (2,1) — never reached, so the search
        // neither enters walls nor escapes pockets.
        assert!(reached.contains_key(&(0, 0)));
        assert!(!reached.contains_key(&(2, 0)), "sealed pocket (2,0) escaped");
    }

    /// Hand-derived from GRID: one step away from (1,1) only (0,1) and (1,2)
    /// are open ((2,1) and (1,0) are walls), so with at most 1 step the
    /// count is start plus those two = 3.
    #[test]
    fn rooms_within_one_step_matches_hand_count() {
        assert_eq!(rooms_within(10, 1), 3);
    }

    /// Still from GRID: from (0,1) the only new open cell is (0,0); from
    /// (1,2) the only new one is (2,2) — so at most 2 steps gives 5 rooms.
    #[test]
    fn rooms_within_two_steps_matches_hand_count() {
        assert_eq!(rooms_within(10, 2), 5);
    }
}