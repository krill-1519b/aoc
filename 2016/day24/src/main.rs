//! AoC 2016 Day 24: Air Duct Spelunking.
//!
//! The map is a rectangular grid of walls (`#`) and open passages (`.`); the
//! ASCII digits mark points of interest — `0` is where the cleaning robot
//! starts and every other digit must be visited at least once. Part One wants
//! the fewest steps for the robot to touch them all; Part Two makes it end
//! its shift back home, asking for the fewest steps of a walk that starts at
//! `0`, visits every other marker at least once, and returns to `0`. Both
//! reduce to: shortest passage distances between the POIs (BFS), then
//! travelling-salesman dynamic programming over subsets of targets; the
//! return leg just adds the distance from the final target back to `0`.

use std::collections::VecDeque;
use std::env;
use std::fs;
use std::path::PathBuf;

/// Parse the raw maze text into a row-major char grid, dropping the final
/// blank line(s) left by the trailing newline(s).
fn parse_grid(input: &str) -> Vec<Vec<char>> {
    let rows: Vec<&str> = input.lines().filter(|l| !l.trim_end().is_empty()).collect();
    assert!(!rows.is_empty(), "empty grid");
    let width = rows[0].len();
    assert!(
        rows.iter().all(|r| r.len() == width),
        "ragged grid rows in puzzle input"
    );
    rows.into_iter().map(|r| r.chars().collect()).collect()
}

/// Breadth-first shortest-passage distances from `start` to every cell.
/// Unreachable cells get -1.
fn bfs(grid: &[Vec<char>], start: (usize, usize)) -> Vec<i32> {
    let (h, w) = (grid.len(), grid[0].len());
    let mut dist = vec![-1i32; h * w];
    let mut q = VecDeque::new();
    dist[start.0 * w + start.1] = 0;
    q.push_back(start);
    while let Some((r, c)) = q.pop_front() {
        for &(dr, dc) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nr, nc) = (r as i64 + dr, c as i64 + dc);
            if !(0..w as i64).contains(&nc) || !(0..h as i64).contains(&nr) {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            let k = nr * w + nc;
            if dist[k] >= 0 || grid[nr][nc] == '#' {
                continue;
            }
            dist[k] = dist[r * w + c] + 1;
            q.push_back((nr, nc));
        }
    }
    dist
}

struct Ducts {
    /// Pairwise shortest distances; index 0 is the `0` start location and
    /// indexes 1..n are the numbered targets in ascending digit order.
    dist: Vec<Vec<i64>>,
}

impl Ducts {
    fn new(input: &str) -> Self {
        let grid = parse_grid(input);
        let w = grid[0].len();
        let mut seen: [Option<(usize, usize)>; 10] = Default::default();
        let mut pts: Vec<(usize, usize)> = Vec::new(); // per digit value
        for (r, row) in grid.iter().enumerate() {
            for (c, ch) in row.iter().enumerate() {
                if ch.is_ascii_digit() {
                    let d = (*ch as u8 - b'0') as usize;
                    assert!(seen[d].is_none(), "duplicate location marker {ch}");
                    seen[d] = Some((r, c));
                }
            }
        }
        assert!(seen[0].is_some(), "no 0 location in grid");
        for d in 0..10 {
            if let Some(p) = seen[d] {
                pts.push(p);
            }
        }
        let dfs: Vec<Vec<i32>> = pts.iter().map(|&p| bfs(&grid, p)).collect();
        let flat = |(r, c): (usize, usize)| r * w + c;
        let dist: Vec<Vec<i64>> = pts
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                let row: Vec<i64> = pts.iter().map(|&q| dfs[i][flat(q)].max(0) as i64).collect();
                for j in 0..pts.len() {
                    assert_eq!(row[j], dfs[j][flat(p)].max(0) as i64, "BFS asymmetry {} {}", i, j);
                }
                row
            })
            .collect();
        Ducts { dist }
    }

    /// Held-Karp DP over the targets: `dp[mask][i]` = best walk from 0
    /// visiting exactly `mask` and ending at target i. Returns the table and
    /// the full mask.
    fn tour_dp(&self) -> (Vec<Vec<i64>>, usize) {
        let n = self.dist.len() - 1; // number of targets
        let full = 1 << n;
        const INF: i64 = i64::MAX / 4;
        let mut dp: Vec<Vec<i64>> = vec![vec![INF; n]; full];
        for i in 0..n {
            dp[1 << i][i] = self.dist[0][i + 1];
        }
        for mask in 1..full {
            for last in 0..n {
                if mask & (1 << last) == 0 || dp[mask][last] == INF {
                    continue;
                }
                for nxt in 0..n {
                    if mask & (1 << nxt) != 0 {
                        continue;
                    }
                    let nm = mask | (1 << nxt);
                    let v = dp[mask][last] + self.dist[last + 1][nxt + 1];
                    if v < dp[nm][nxt] {
                        dp[nm][nxt] = v;
                    }
                }
            }
        }
        (dp, full - 1)
    }
}

/// Part One: fewest steps for one robot to visit every numbered location.
fn fewest_steps_single_robot(input: &str) -> i64 {
    let d = Ducts::new(input);
    let (dp, full) = d.tour_dp();
    (0..dp[0].len()).map(|i| dp[full][i]).min().unwrap_or(0)
}

/// Part Two: fewest steps to start at 0, visit every numbered location at
/// least once, and come back to 0. Same Held-Karp table as Part One, plus
/// the distance from the final target home.
fn fewest_steps_round_trip(input: &str) -> i64 {
    let d = Ducts::new(input);
    let (dp, full) = d.tour_dp();
    let n = dp[0].len();
    (0..n).map(|i| dp[full][i] + d.dist[i + 1][0]).min().unwrap_or(0)
}

fn main() {
    let input = load_input();
    println!(
        "Part A (one robot, every location) : {}",
        fewest_steps_single_robot(&input)
    );
    println!(
        "Part B (round trip back to 0) : {}",
        fewest_steps_round_trip(&input)
    );
}

fn load_input() -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = std::env::current_dir() {
        candidates.push(dir.join("input.txt"));
    }
    if let Ok(dir) = env::var("CARGO_MANIFEST_DIR") {
        candidates.push(PathBuf::from(dir).join("input.txt"));
    }
    for path in candidates {
        if path.exists() {
            return fs::read_to_string(&path).expect("failed to read input.txt");
        }
    }
    eprintln!("could not find input.txt");
    std::process::exit(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###########
#0.1.....2#
#.#######.#
#4.......3#
###########";

    /// Four rooms hanging off a central junction: reaching another room costs
    /// a round trip back through the corridor by 0, so both parts are paid in
    /// chunky hops between rooms (tour 20, homecoming adds the closing leg).
    const ROOMS: &str = "\
#######
#1###2#
#.#.#.#
#..0..#
#.#.#.#
#3###4#
#######";

    #[test]
    fn statement_example_part_one() {
        // Statement trace: 0->4 (2), 4->1 (4), 1->2 (6), 2->3 (2) = 14, the
        // minimum.
        assert_eq!(fewest_steps_single_robot(EXAMPLE), 14);
    }

    #[test]
    fn statement_example_part_two() {
        // Best open tour ends at 3 or 4 (14 steps); the shortest return leg
        // is 4 -> 0 (2), giving 0->1(2)->2(6)->3(2)->4(8)->0(2) = 20.
        assert_eq!(fewest_steps_round_trip(EXAMPLE), 20);
    }

    #[test]
    fn rooms_shape_round_trip() {
        // Hand-derived: entering any room costs 4; vertical neighbours
        // (1/3, 2/4) are 4 apart, horizontal/far pairs 8. Single tour =
        // 4 + 4 + 8 + 4 = 20 in the best order; the closing hop from either
        // corner band cost 4 more -> 24.
        assert_eq!(fewest_steps_single_robot(ROOMS), 20);
        assert_eq!(fewest_steps_round_trip(ROOMS), 24);
    }

    #[test]
    fn real_input_anchors() {
        // Anchored after cross-checking against an independent Node
        // implementation over the same bytes.
        let input = include_str!("../input.txt");
        assert_eq!(fewest_steps_single_robot(input), 500);
        assert_eq!(fewest_steps_round_trip(input), 748);
    }
}