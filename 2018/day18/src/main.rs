use std::collections::HashMap;
use std::env;
use std::fs;

/// Parses the acre grid; every line must be the same non-empty width of
/// '.', '|', or '#'.
fn parse(input: &str) -> Vec<Vec<char>> {
    let lines: Vec<&str> = input.lines().map(str::trim_end).collect();
    assert!(!lines.is_empty(), "empty input");
    let w = lines[0].chars().count();
    let grid: Vec<Vec<char>> = lines
        .iter()
        .map(|l| {
            let row: Vec<char> = l.chars().collect();
            assert_eq!(row.len(), w, "ragged grid line {:?}", l);
            for &c in &row {
                assert!(matches!(c, '.' | '|' | '#'), "bad acre {:?}", c);
            }
            row
        })
        .collect();
    grid
}

fn render(grid: &[Vec<char>]) -> String {
    grid.iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// One simultaneous minute: each acre's fate depends only on the counts of
/// tree/lumberyard acres among its eight neighbors at the start of the minute.
fn step(grid: &[Vec<char>]) -> Vec<Vec<char>> {
    let h = grid.len();
    let w = grid[0].len();
    let mut next = vec![vec!['.'; w]; h];
    for y in 0..h {
        for x in 0..w {
            let (mut trees, mut yards) = (0u32, 0u32);
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i64 + dx;
                    let ny = y as i64 + dy;
                    if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                        continue; // missing edge acres aren't counted
                    }
                    match grid[ny as usize][nx as usize] {
                        '|' => trees += 1,
                        '#' => yards += 1,
                        _ => {}
                    }
                }
            }
            next[y][x] = match grid[y][x] {
                '.' => {
                    if trees >= 3 {
                        '|'
                    } else {
                        '.'
                    }
                }
                '|' => {
                    if yards >= 3 {
                        '#'
                    } else {
                        '|'
                    }
                }
                // Stays a yard with at least one other yard AND one tree;
                // otherwise cleared to open ground.
                '#' => {
                    if yards >= 1 && trees >= 1 {
                        '#'
                    } else {
                        '.'
                    }
                }
                _ => unreachable!(),
            };
        }
    }
    next
}

/// Total resource value: wooded acres × lumberyard acres.
fn value(grid: &[Vec<char>]) -> i64 {
    let t = grid.iter().flatten().filter(|&&c| c == '|').count();
    let y = grid.iter().flatten().filter(|&&c| c == '#').count();
    (t * y) as i64
}

/// Value after `target` minutes. The dynamics are deterministic on a finite
/// state space, so once a state repeats we have a cycle: replay from the
/// start to the equivalent minute inside the cycle instead of stepping all
/// the way to `target`.
fn value_after(grid: &[Vec<char>], target: u64) -> i64 {
    let key = |g: &[Vec<char>]| -> String { g.iter().flatten().collect() };
    let mut seen: HashMap<String, u64> = HashMap::new();
    let mut state = grid.to_vec();
    seen.insert(key(&state), 0);
    let mut minute = 0u64;
    while minute < target {
        state = step(&state);
        minute += 1;
        let k = key(&state);
        if let Some(&first) = seen.get(&k) {
            let period = minute - first;
            assert!(period > 0);
            let equiv = first + (target - first) % period;
            let mut s = grid.to_vec();
            for _ in 0..equiv {
                s = step(&s);
            }
            return value(&s);
        }
        seen.insert(k, minute);
    }
    value(&state)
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
    let grid = parse(&input);
    println!("Part A (value after 10 minutes): {}", value_after(&grid, 10));
    println!(
        "Part B (value after 1e9 minutes): {}",
        value_after(&grid, 1_000_000_000)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's 10×10 example, transcribed from the live page.
    const EXAMPLE: &str = ".#.#...|#.\n.....#|##|\n.|..|...#.\n..|#.....#\n#.#|||#|#|\n...#.||...\n.|....|...\n||...#|.#|\n|.||||..|.\n...#.|..|.";

    const MIN1: &str = ".......##.\n......|###\n.|..|...#.\n..|#||...#\n..##||.|#|\n...#||||..\n||...|||..\n|||||.||.|\n||||||||||\n....||..|.";

    const MIN2: &str = ".......#..\n......|#..\n.|.|||....\n..##|||..#\n..###|||#|\n...#|||||.\n|||||||||.\n||||||||||\n||||||||||\n.|||||||||";

    const MIN10: &str = ".||##.....\n||###.....\n||##......\n|##.....##\n|##.....##\n|##....##|\n||##.####|\n||#####|||\n||||#|||||\n||||||||||";

    #[test]
    fn example_matches_statement_frames() {
        let g = parse(EXAMPLE);
        let m1 = step(&g);
        assert_eq!(render(&m1), MIN1);
        let m2 = step(&m1);
        assert_eq!(render(&m2), MIN2);
        let mut s = g.clone();
        for _ in 0..10 {
            s = step(&s);
        }
        assert_eq!(render(&s), MIN10);
        // Pinned in the statement: 37 wooded × 31 yards = 1147.
        assert_eq!(value(&s), 1147);
    }

    #[test]
    fn real_input_shape() {
        let input = load_input();
        let grid = parse(&input);
        assert_eq!(grid.len(), 50, "expected 50 rows");
        for row in &grid {
            assert_eq!(row.len(), 50, "expected 50 cols");
        }
    }
}