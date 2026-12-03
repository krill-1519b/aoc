use std::env;
use std::fs;

const GRID_SIZE: usize = 100;

/// Parse `#`/`.` rows into a flat row-major grid.
fn parse_grid(input: &str) -> Result<Vec<bool>, String> {
    let mut out = Vec::new();
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if line.len() != GRID_SIZE || line.bytes().any(|b| b != b'#' && b != b'.') {
            return Err(format!("expected a {GRID_SIZE}-character #/. row, got: {line}"));
        }
        out.extend(line.bytes().map(|b| b == b'#'));
    }
    if out.len() != GRID_SIZE * GRID_SIZE {
        return Err(format!(
            "expected {GRID_SIZE}x{GRID_SIZE} grid, got {} cells",
            out.len()
        ));
    }
    Ok(out)
}

fn idx(x: usize, y: usize) -> usize {
    y * GRID_SIZE + x
}

fn in_bounds(i: i64, n: usize) -> bool {
    i >= 0 && (i as usize) < n
}

/// Count lit neighbors of cell (x, y); missing cells outside the grid count
/// as off.
fn lit_neighbors(g: &[bool], x: usize, y: usize) -> u32 {
    let mut c = 0u32;
    let (x, y) = (x as i64, y as i64);
    for dy in -1i64..=1 {
        for dx in -1i64..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x + dx;
            let ny = y + dy;
            if in_bounds(nx, GRID_SIZE)
                && in_bounds(ny, GRID_SIZE)
                && g[idx(nx as usize, ny as usize)]
            {
                c += 1;
            }
        }
    }
    c
}

/// One simultaneous update step. When `corners_stay_on`, the four corner
/// lights are forced lit every generation (the enhanced version's rule).
fn step(g: &[bool], corners_stay_on: bool) -> Vec<bool> {
    let n = GRID_SIZE;
    let mut next = vec![false; n * n];
    for y in 0..n {
        for x in 0..n {
            let corner = corners_stay_on && (x == 0 || x == n - 1) && (y == 0 || y == n - 1);
            if corner {
                next[idx(x, y)] = true;
                continue;
            }
            let k = lit_neighbors(g, x, y);
            next[idx(x, y)] = if g[idx(x, y)] { k == 2 || k == 3 } else { k == 3 };
        }
    }
    next
}

/// Animate `steps` generations from the initial configuration and report how
/// many lights end up on. With `corners_stay_on`, the corners are treated as
/// permanently lit (they start on and count as on for their neighbors).
fn animate(input: &str, steps: u32, corners_stay_on: bool) -> Result<u32, String> {
    let mut g = parse_grid(input)?;
    if corners_stay_on {
        let n = GRID_SIZE;
        for &(x, y) in &[(0, 0), (n - 1, 0), (0, n - 1), (n - 1, n - 1)] {
            g[idx(x, y)] = true;
        }
    }
    for _ in 0..steps {
        g = step(&g, corners_stay_on);
    }
    Ok(g.iter().filter(|&&on| on).count() as u32)
}

/// Part One: lights on after 100 steps.
fn part_one(input: &str) -> Result<u32, String> {
    animate(input, 100, false)
}

/// Part Two: lights on after 100 steps with the four corners never turned
/// off (stuck-on corner bulbs).
fn part_two(input: &str) -> Result<u32, String> {
    animate(input, 100, true)
}

fn load_input() -> String {
    for dir in [env::current_dir().unwrap(), env!("CARGO_MANIFEST_DIR").into()] {
        let p = dir.join("input.txt");
        if let Ok(text) = fs::read_to_string(p) {
            return text;
        }
    }
    panic!("input.txt not found");
}

fn main() {
    let input = load_input();
    let part_a = part_one(&input).expect("part one");
    let part_b = part_two(&input).expect("part two");
    println!("Part A (lights on after 100 steps) : {part_a}");
    println!(
        "Part B (lights on after 100 steps, four corner lights stuck on) : {part_b}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's 6x6 worked example, re-derived verbatim from the live
    /// puzzle page: `example[0]` is the initial state, `example[k]` the state
    /// after k steps.
    const EXAMPLE: [&str; 5] = [
        ".#.#.#\n...##.\n#....#\n..#...\n#.#..#\n####..",
        "..##..\n..##.#\n...##.\n......\n#.....\n#.##..",
        "..###.\n......\n..###.\n......\n.#....\n.#....",
        "...#..\n......\n...#..\n..##..\n......\n......",
        "......\n......\n..##..\n..##..\n......\n......",
    ];

    /// Step the given rectangular grid once under the same rules (this test
    /// helper is sized for the 6x6 statement examples only). With
    /// `locked_corners`, the four corner cells are forced lit every step.
    fn step_small(g: &[bool], locked_corners: bool) -> Vec<bool> {
        const S: usize = 6;
        let mut next = vec![false; S * S];
        for y in 0..S {
            for x in 0..S {
                if locked_corners && (x == 0 || x == S - 1) && (y == 0 || y == S - 1) {
                    next[y * S + x] = true;
                    continue;
                }
                let mut k = 0u32;
                let (x, y) = (x as i64, y as i64);
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x + dx;
                        let ny = y + dy;
                        if nx >= 0 && ny >= 0 && (nx as usize) < S && (ny as usize) < S {
                            if g[ny as usize * S + nx as usize] {
                                k += 1;
                            }
                        }
                    }
                }
                let i = (y as usize) * S + (x as usize);
                next[i] = if g[i] { k == 2 || k == 3 } else { k == 3 };
            }
        }
        next
    }

    fn small_lines(g: &[bool]) -> String {
        (0..6)
            .map(|y| {
                (0..6)
                    .map(|x| if g[y * 6 + x] { '#' } else { '.' })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn example_reaches_each_printed_state_and_counts_four_after_four_steps() {
        let mut g: Vec<bool> = EXAMPLE[0]
            .chars()
            .filter(|c| *c != '\n')
            .map(|c| c == '#')
            .collect();
        for expected in &EXAMPLE[1..] {
            g = step_small(&g, false);
            assert_eq!(&small_lines(&g), expected);
        }
        assert_eq!(g.iter().filter(|&&on| on).count(), 4);
    }

    /// Part Two worked example from the live puzzle page: the same 6x6 grid
    /// but with the four corners stuck on; it runs like this (stated
    /// verbatim) —
    ///   initial:  ##.#.# / ...##. / #....# / ..#... / #.#..# / ####.#
    ///   after 5 steps: 17 lights on.
    #[test]
    fn corner_locked_example_counts_seventeen_after_five_steps() {
        let mut g: Vec<bool> = "##.#.#\n...##.\n#....#\n..#...\n#.#..#\n####.#"
            .chars()
            .filter(|c| *c != '\n')
            .map(|c| c == '#')
            .collect();
        for expected in &[
            "#.##.#\n####.#\n...##.\n......\n#...#.\n#.####",
            "#..#.#\n#....#\n.#.##.\n...##.\n.#..##\n##.###",
            "#...##\n####.#\n..##.#\n......\n##....\n####.#",
            "#.####\n#....#\n...#..\n.##...\n#.....\n#.#..#",
            "##.###\n.##..#\n.##...\n.##...\n#.#...\n##...#",
        ] {
            g = step_small(&g, true);
            assert_eq!(&small_lines(&g), expected);
        }
        assert_eq!(g.iter().filter(|&&on| on).count(), 17);
    }

    #[test]
    fn edge_and_out_of_bounds_neighbors_count_as_off() {
        // Corner cell with three lit neighbors along its two edges turns on.
        let mut g = vec![false; GRID_SIZE * GRID_SIZE];
        g[idx(1, 0)] = true;
        g[idx(0, 1)] = true;
        g[idx(1, 1)] = true;
        let next = step(&g, false);
        assert!(next[idx(0, 0)]);
    }

    #[test]
    fn malformed_rows_are_errors() {
        let mut s = String::new();
        for _ in 0..GRID_SIZE {
            s.push_str(&".".repeat(GRID_SIZE));
            s.push('\n');
        }
        assert!(parse_grid(&s).is_ok());

        // A non-#/. character anywhere rejects the grid.
        let bad = s.replacen('.', "x", 1);
        assert!(parse_grid(&bad).is_err());

        // Wrong number of rows rejects the grid.
        assert!(parse_grid(".\n..\n").is_err());
    }
}