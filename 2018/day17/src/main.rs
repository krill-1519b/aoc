use std::env;
use std::fs;

/// Parsed scan: a clay grid spanning [x0, x0+width) in x and [0, max_y] in y
/// (the spring sits at y=0, nothing exists above it), plus the y-band of the
/// original clay data that counting is restricted to.
struct Scan {
    /// Flat grid, idx = (x - x0) * height + y; true = clay.
    clay: Vec<bool>,
    x0: i64,
    width: usize,
    height: usize,
    min_y: i64,
    max_y: i64,
}

const SPRING_X: i64 = 500;
/// Padding around the clay's x-extent: sideways flow must never need to
/// leave the grid (spreading requires blocked ground below, and the first
/// blocking ever encountered is clay, which lives inside the extent).
const PAD: i64 = 8;

fn split_range(s: &str) -> (i64, i64) {
    let mut it = s.split("..");
    (
        it.next().expect("range low").trim().parse().expect("low value"),
        it.next().expect("range high").trim().parse().expect("high value"),
    )
}

/// Parses clay veins of the forms "x=A, y=B..C" and "y=A, x=B..C".
fn parse(input: &str) -> Scan {
    // (fixed axis is x, fixed coordinate, low, high)
    let mut veins: Vec<(bool, i64, i64, i64)> = Vec::new();
    let (mut min_x, mut max_x, mut min_y, mut max_y) =
        (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(rest) = line.strip_prefix("x=") {
            let (fx, ry) = rest.split_once(',').expect("comma in x= vein");
            let (lo, hi) = split_range(ry.trim().strip_prefix("y=").expect("y= part"));
            let fx: i64 = fx.trim().parse().expect("x value");
            veins.push((true, fx, lo, hi));
            min_x = min_x.min(fx);
            max_x = max_x.max(fx);
            min_y = min_y.min(lo);
            max_y = max_y.max(hi);
        } else {
            let rest = line.strip_prefix("y=").expect("vein starts with x= or y=");
            let (fy, rx) = rest.split_once(',').expect("comma in y= vein");
            let (lo, hi) = split_range(rx.trim().strip_prefix("x=").expect("x= part"));
            let fy: i64 = fy.trim().parse().expect("y value");
            veins.push((false, fy, lo, hi));
            min_y = min_y.min(fy);
            max_y = max_y.max(fy);
            min_x = min_x.min(lo);
            max_x = max_x.max(hi);
        }
    }
    let x0 = min_x - PAD;
    let width = (max_x - min_x + 1 + 2 * PAD) as usize;
    let height = (max_y + 1) as usize; // rows 0..=max_y
    let mut clay = vec![false; width * height];
    for &(is_x, fixed, lo, hi) in &veins {
        if is_x {
            for y in lo..=hi {
                clay[(fixed - x0) as usize * height + y as usize] = true;
            }
        } else {
            for x in lo..=hi {
                clay[(x - x0) as usize * height + fixed as usize] = true;
            }
        }
    }
    Scan { clay, x0, width, height, min_y, max_y }
}

impl Scan {
    fn idx(&self, x: i64, y: i64) -> usize {
        (x - self.x0) as usize * self.height + y as usize
    }
    fn x_of(&self, t: usize) -> i64 {
        (t / self.height) as i64 + self.x0
    }
    fn y_of(&self, t: usize) -> i64 {
        (t % self.height) as i64
    }
    fn in_x_range(&self, x: i64) -> bool {
        (self.x0..self.x0 + self.width as i64).contains(&x)
    }
}

/// One flood pass from the spring over tiles not holding settled water.
/// Movement follows the statement: water falls when it can, and only spreads
/// sideways when it cannot fall. Settled water acts as ground. Returns
/// whether any tile was newly reached.
fn flood(scan: &Scan, settled: &[bool], reached: &mut Vec<bool>) -> bool {
    let n = scan.clay.len();
    let mut grew = false;
    let mut seen = vec![false; n];
    let mut stack = vec![scan.idx(SPRING_X, 0)];
    // Re-expand everything reached (and still free) in earlier passes too:
    // new settled tiles change where water can go from each of them. Settled
    // tiles never seed — water does not flow through resting water.
    stack.extend((0..n).filter(|&t| reached[t] && !settled[t]));
    for &t in &stack {
        seen[t] = true;
    }
    while let Some(t) = stack.pop() {
        if !reached[t] {
            reached[t] = true;
            grew = true;
        }
        let x = scan.x_of(t);
        let y = scan.y_of(t);
        if y == scan.max_y {
            continue; // ground below is open space outside the scan: out it falls
        }
        let b = scan.idx(x, y + 1);
        if !scan.clay[b] && !settled[b] {
            if !seen[b] {
                seen[b] = true;
                stack.push(b);
            }
        } else {
            for nx in [x - 1, x + 1] {
                assert!(scan.in_x_range(nx), "flow escaped the padded grid");
                let nb = scan.idx(nx, y);
                if scan.clay[nb] || settled[nb] {
                    continue;
                }
                if !seen[nb] {
                    seen[nb] = true;
                    stack.push(nb);
                }
            }
        }
    }
    grew
}

/// Settles water band by band, deepest band first. A reached tile comes to
/// rest when its below is blocked (clay or settled water) and no flow path
/// leads it out of the world below max_y. Whether a tile can drain depends on
/// what has already settled, and settling a band reroutes the flow — so after
/// every band the water is flooded again before the next band is judged.
/// Judging shallow tiles before the deep structures under them have resolved
/// is what makes naive fixpoint settling seal flow paths too early. Returns
/// whether anything settled during the call.
fn settle_bands(scan: &Scan, settled: &mut Vec<bool>, reached: &mut Vec<bool>) -> bool {
    let n = scan.clay.len();
    let mut grew_any = false;
    loop {
        let drain = drainable(scan, settled);
        let mut target: Option<i64> = None;
        for t in 0..n {
            if settled[t] || !reached[t] || drain[t] {
                continue;
            }
            let y = scan.y_of(t);
            if y == scan.max_y {
                continue; // open below: water falls out, never rests here
            }
            let b = scan.idx(scan.x_of(t), y + 1);
            if scan.clay[b] || settled[b] {
                target = Some(target.map_or(y, |m| m.max(y)));
            }
        }
        let target = match target {
            Some(t) => t,
            None => return grew_any,
        };
        let mut grew = false;
        for t in 0..n {
            if settled[t] || !reached[t] || drain[t] {
                continue;
            }
            let y = scan.y_of(t);
            if y != target {
                continue;
            }
            let b = scan.idx(scan.x_of(t), y + 1);
            if scan.clay[b] || settled[b] {
                settled[t] = true;
                grew = true;
            }
        }
        if !grew {
            return grew_any;
        }
        grew_any = true;
        flood(scan, settled, reached);
    }
}

/// Reverse reachability from the world's only exit: tiles from which water
/// can flow out below max_y, following the same fall-then-spread movement
/// rules; settled water blocks flow.
fn drainable(scan: &Scan, settled: &[bool]) -> Vec<bool> {
    let n = scan.clay.len();
    let mut d = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    // Seeds: free sand tiles on the bottom row — water there falls out.
    for xi in 0..scan.width {
        let t = xi * scan.height + scan.max_y as usize;
        if !scan.clay[t] && !settled[t] {
            d[t] = true;
            stack.push(t);
        }
    }
    while let Some(t) = stack.pop() {
        let x = scan.x_of(t);
        let y = scan.y_of(t);
        // Fall predecessor: the tile directly above (this tile is its open
        // ground, so it falls into us whenever it is free sand).
        if y > 0 {
            let p = t - 1;
            if !scan.clay[p] && !settled[p] && !d[p] {
                d[p] = true;
                stack.push(p);
            }
        }
        // Spread predecessors: side neighbours whose own below is blocked.
        for nx in [x - 1, x + 1] {
            if !scan.in_x_range(nx) {
                continue;
            }
            let p = scan.idx(nx, y);
            if scan.clay[p] || settled[p] || d[p] {
                continue;
            }
            let blocked = if y == scan.max_y {
                false // below open: such a tile exits, it never spreads
            } else {
                let pb = scan.idx(nx, y + 1);
                scan.clay[pb] || settled[pb]
            };
            if blocked {
                d[p] = true;
                stack.push(p);
            }
        }
    }
    d
}

/// Runs the simulation to its final state and returns
/// (tiles reached within the clay's y-band, tiles holding settled water).
fn simulate(scan: &Scan) -> (usize, usize) {
    let n = scan.clay.len();
    assert!(!scan.clay[scan.idx(SPRING_X, 0)], "spring buried in clay");
    let mut settled = vec![false; n];
    let mut reached = vec![false; n];
    loop {
        let reached_grew = flood(scan, &settled, &mut reached);
        let settled_grew = settle_bands(scan, &mut settled, &mut reached);
        if !reached_grew && !settled_grew {
            break;
        }
    }
    let part_a = (0..n)
        .filter(|&t| reached[t] && scan.min_y <= scan.y_of(t) && scan.y_of(t) <= scan.max_y)
        .count();
    let part_b = settled.iter().filter(|&&s| s).count();
    (part_a, part_b)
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
    let scan = parse(&input);
    let (a, b) = simulate(&scan);
    println!(
        "Part A (tiles reached, y {}..={}): {}",
        scan.min_y, scan.max_y, a
    );
    println!("Part B (tiles with water at rest): {}", b);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's example scan; Part One answer pinned in the text: 57.
    const EXAMPLE: &str = "x=495, y=2..7
y=7, x=495..501
x=501, y=3..7
x=498, y=2..4
x=506, y=1..2
x=498, y=10..13
x=504, y=10..13
y=13, x=498..504";

    #[test]
    fn statement_example_reaches_57() {
        let scan = parse(EXAMPLE);
        let (a, b) = simulate(&scan);
        assert_eq!(a, 57);
        // No part-two example is printed in the statement; 29 is counted off
        // its final render: right cell rows 3-4 (4), basin rows 5-6 (10),
        // reservoir rows 10-12 × x=499..503 (15).
        assert_eq!(b, 29);
    }

    /// Parsing spot-checks: bounds and individual clay cells, both vein
    /// orientations.
    #[test]
    fn parses_both_vein_orientations() {
        let scan = parse("x=4, y=1..3\ny=9, x=2..6");
        assert_eq!((scan.min_y, scan.max_y), (1, 9));
        assert!(scan.clay[scan.idx(4, 1)] && scan.clay[scan.idx(4, 3)]);
        assert!(!scan.clay[scan.idx(4, 4)]);
        assert!(scan.clay[scan.idx(2, 9)] && scan.clay[scan.idx(6, 9)]);
        assert!(!scan.clay[scan.idx(7, 9)]);
    }

    /// Hand-computed sealed cup around the spring: walls x=498/x=502 from
    /// y=0..5, floor y=5 across 498..502. Water fills the interior 499..501
    /// × 0..4 completely: 15 reached, all 15 settle.
    #[test]
    fn sealed_cup_fills_and_settles() {
        let scan = parse("x=498, y=0..5\ny=5, x=498..502\nx=502, y=0..5");
        let (a, b) = simulate(&scan);
        assert_eq!((a, b), (15, 15));
    }

    /// Same cup with a hole in the floor at x=500: water falls straight
    /// through and out of the world; nothing settles, and falling water does
    /// not spread sideways past the hole.
    #[test]
    fn holed_floor_drains_completely() {
        let scan = parse(
            "x=498, y=0..5\ny=5, x=498..499\ny=5, x=501..502\nx=502, y=0..5",
        );
        let (a, b) = simulate(&scan);
        // Only column 500, rows 0..=5 (max_y), is reached; none settles.
        assert_eq!((a, b), (6, 0));
    }

    #[test]
    fn real_input_shape() {
        let input = load_input();
        let scan = parse(&input);
        assert!(scan.clay.iter().any(|&c| c), "no clay parsed");
        assert!(scan.in_x_range(SPRING_X), "spring outside grid");
        assert!(!scan.clay[scan.idx(SPRING_X, 0)], "spring on clay");
        assert!(scan.min_y >= 0);
        for line in input.lines() {
            assert!(line.starts_with('x') || line.starts_with('y'), "odd line {:?}", line);
        }
    }
}