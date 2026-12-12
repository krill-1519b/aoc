use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::env;
use std::fs;

/// Region types (erosion level modulo 3).
const ROCKY: u8 = 0;
const WET: u8 = 1;
const NARROW: u8 = 2;
/// Equipment choices; the torch is carried at the start and required at the
/// target.
const TORCH: u8 = 0;
const GEAR: u8 = 1;
const NONE: u8 = 2;
/// Minutes to switch equipment (to anything, in any valid direction).
const SWITCH_COST: u64 = 7;

/// Whether `tool` may be equipped in (hence move through) a region of
/// `region`: rocky takes torch or gear, wet takes gear or nothing, narrow
/// takes torch or nothing.
fn tool_ok(tool: u8, region: u8) -> bool {
    matches!(
        (tool, region),
        (TORCH, ROCKY) | (TORCH, NARROW) | (GEAR, ROCKY) | (GEAR, WET) | (NONE, WET) | (NONE, NARROW)
    )
}

/// Parses `depth: N` and `target: X,Y` (X then Y) from the scan.
fn parse(input: &str) -> (u64, (u64, u64)) {
    let mut depth = None;
    let mut target = None;
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(rest) = line.strip_prefix("depth:") {
            depth = Some(rest.trim().parse().expect("depth"));
        } else if let Some(rest) = line.strip_prefix("target:") {
            let mut f = rest.trim().split(',');
            let x: u64 = f.next().expect("target x").trim().parse().expect("x");
            let y: u64 = f.next().expect("target y").trim().parse().expect("y");
            assert!(f.next().is_none(), "extra fields in {:?}", line);
            target = Some((x, y));
        } else {
            panic!("unrecognized line {:?}", line);
        }
    }
    (depth.expect("depth line"), target.expect("target line"))
}

/// Erosion level of every region in the rectangle 0..=max_x × 0..=max_y.
/// Row-major: grid[y][x]. Each cell depends only on its left and upper
/// neighbors, so one sweep fills everything. Geologic-index rules are
/// applied in statement order (first applicable wins).
fn erosion_grid(depth: u64, max_x: u64, max_y: u64, target: (u64, u64)) -> Vec<Vec<u64>> {
    let mut grid = vec![vec![0; (max_x + 1) as usize]; (max_y + 1) as usize];
    for y in 0..=max_y {
        for x in 0..=max_x {
            let index = if (x, y) == (0, 0) || (x, y) == target {
                0
            } else if y == 0 {
                x * 16807
            } else if x == 0 {
                y * 48271
            } else {
                grid[y as usize - 1][x as usize] * grid[y as usize][x as usize - 1]
            };
            grid[y as usize][x as usize] = (index + depth) % 20183;
        }
    }
    grid
}

/// Region type from erosion level: 0 rocky, 1 wet, 2 narrow.
fn risk(grid: &[Vec<u64>], x: u64, y: u64) -> u64 {
    grid[y as usize][x as usize] % 3
}

fn total_risk(depth: u64, target: (u64, u64)) -> u64 {
    let (tx, ty) = target;
    let grid = erosion_grid(depth, tx, ty, target);
    let mut sum = 0;
    for y in 0..=ty {
        for x in 0..=tx {
            sum += risk(&grid, x, y);
        }
    }
    sum
}

/// Region types over the search rectangle 0..=max_x × 0..=max_y.
fn type_grid(depth: u64, max_x: u64, max_y: u64, target: (u64, u64)) -> Vec<u8> {
    let grid = erosion_grid(depth, max_x, max_y, target);
    let mut types = vec![0; grid.len() * (max_x as usize + 1)];
    for (y, row) in grid.iter().enumerate() {
        for (x, &e) in row.iter().enumerate() {
            types[y * (max_x as usize + 1) + x] = (e % 3) as u8;
        }
    }
    types
}

/// Fewest minutes to reach the target with the torch equipped, starting at
/// the mouth with the torch. Moves cost one minute and require the current
/// tool to permit the destination's type; equipping anything else valid in
/// the current region costs seven. The search rectangle bounds both axes
/// generously — callers cross-check that a larger rectangle changes nothing.
fn fastest(depth: u64, target: (u64, u64), max_x: u64, max_y: u64) -> u64 {
    let (tx, ty) = target;
    assert!(tx <= max_x && ty <= max_y, "target outside rectangle");
    let w = (max_x + 1) as usize;
    let h = (max_y + 1) as usize;
    let types = type_grid(depth, max_x, max_y, target);
    assert_eq!(types[0], ROCKY, "mouth must accept the torch");
    assert_eq!(types[ty as usize * w + tx as usize], ROCKY, "target must be rocky");
    // Node index: (y * w + x) * 3 + tool.
    let start = TORCH as usize;
    assert!(tool_ok(TORCH, types[0]));
    let goal = 3 * (ty as usize * w + tx as usize) + TORCH as usize;
    let mut dist = vec![u64::MAX; h * w * 3];
    dist[start] = 0;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u64, start)));
    while let Some(Reverse((d, node))) = heap.pop() {
        if d > dist[node] {
            continue;
        }
        if node == goal {
            return d;
        }
        let tool = (node % 3) as u8;
        let cell = node / 3;
        let (x, y) = ((cell % w) as u64, (cell / w) as u64);
        // Switch equipment (valid in the current region).
        let region = types[cell];
        for next_tool in 0..3 {
            if next_tool != tool && tool_ok(next_tool, region) {
                let nn = cell * 3 + next_tool as usize;
                let nd = d + SWITCH_COST;
                if nd < dist[nn] {
                    dist[nn] = nd;
                    heap.push(Reverse((nd, nn)));
                }
            }
        }
        // Move to an adjacent region the current tool may enter.
        for &(dx, dy) in &[(1i64, 0), (0, 1), (-1, 0), (0, -1)] {
            let nx = x as i64 + dx;
            let ny = y as i64 + dy;
            if nx < 0 || ny < 0 || nx > max_x as i64 || ny > max_y as i64 {
                continue;
            }
            let ncell = ny as usize * w + nx as usize;
            if !tool_ok(tool, types[ncell]) {
                continue;
            }
            let nn = ncell * 3 + tool as usize;
            let nd = d + 1;
            if nd < dist[nn] {
                dist[nn] = nd;
                heap.push(Reverse((nd, nn)));
            }
        }
    }
    unreachable!("target unreachable within the rectangle")
}

fn load_input() -> String {
    let candidates = [
        "input.txt".to_string(),
        format!("{}/input.txt", env!("CARGO_MANIFEST_DIR")),
    ];
    for path in &candidates {
        if let Ok(s) = fs::read_to_string(path) {
            return s;
        }
    }
    eprintln!("error: no input.txt found (looked in cwd and manifest dir)");
    std::process::exit(1);
}

fn main() {
    let input = load_input();
    let (depth, target) = parse(&input);
    println!("Part A (total risk level): {}", total_risk(depth, target));
    // Two search rectangles that must agree: if enlarging the box changes
    // nothing, truncation was not binding on the optimal route.
    let (tx, ty) = target;
    let small = fastest(depth, target, tx + 300, ty + 300);
    let large = fastest(depth, target, tx + 2000, ty + 2000);
    assert_eq!(small, large, "search rectangle too small");
    println!("Part B (fewest minutes to the target): {}", small);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cells spelled out individually in the statement example
    /// (depth 510, target 10,10).
    #[test]
    fn example_cells_match_statement() {
        let (depth, target) = (510, (10, 10));
        let grid = erosion_grid(depth, 10, 10, target);
        // (0,0): erosion 510, rocky.
        assert_eq!(grid[0][0], 510);
        assert_eq!(risk(&grid, 0, 0), 0);
        // (1,0): 1*16807 + 510 = 17317, wet.
        assert_eq!(grid[0][1], 17317);
        assert_eq!(risk(&grid, 1, 0), 1);
        // (0,1): 1*48271 + 510 = 8415, rocky.
        assert_eq!(grid[1][0], 8415);
        assert_eq!(risk(&grid, 0, 1), 0);
        // (1,1): 8415 * 17317 + 510 mod 20183 = 1805, narrow.
        assert_eq!(grid[1][1], 1805);
        assert_eq!(risk(&grid, 1, 1), 2);
        // (10,10): target, erosion 510, rocky.
        assert_eq!(grid[10][10], 510);
        assert_eq!(risk(&grid, 10, 10), 0);
    }

    /// The statement's rendered 16×16 corner of the same example cave,
    /// with M at 0,0 and T at 10,10 (both rocky in substance).
    #[test]
    fn example_map_matches_statement_render() {
        const MAP: &str = "\
M=.|=.|.|=.|=|=.
.|=|=|||..|.=...
.==|....||=..|==
=.|....|.==.|==.
=|..==...=.|==..
=||.=.=||=|=..|=
|.=.===|||..=..|
|..==||=.|==|===
.=..===..=|.|||.
.======|||=|=.|=
.===|=|===T===||
=|||...|==..|=.|
=.=|=.=..=.||==|
||=|=...|==.=|==
|=.=||===.|||===
||.|==.|.|.||=||";
        let glyphs = ['.', '=', '|'];
        let grid = erosion_grid(510, 15, 15, (10, 10));
        for (y, row) in MAP.lines().enumerate() {
            assert_eq!(row.len(), 16, "row {} width", y);
            for (x, ch) in row.chars().enumerate() {
                // M and T mark the mouth and target, which are rocky (= '.').
                let ch = if ch == 'M' || ch == 'T' { '.' } else { ch };
                assert_eq!(ch, glyphs[risk(&grid, x as u64, y as u64) as usize], "cell ({}, {})", x, y);
            }
        }
    }

    /// The statement example's headline number.
    #[test]
    fn example_total_risk_is_114() {
        assert_eq!(total_risk(510, (10, 10)), 114);
    }

    /// The statement pins the example cave's fastest torch-to-target time
    /// at 45 minutes (24 moves plus three seven-minute switches).
    #[test]
    fn example_fastest_is_45() {
        assert_eq!(fastest(510, (10, 10), 70, 70), 45);
    }

    /// Real-input shape sanity.
    #[test]
    fn real_input_shape() {
        let (depth, target) = parse(&load_input());
        assert_eq!(depth, 9171);
        assert_eq!(target, (7, 721));
    }
}