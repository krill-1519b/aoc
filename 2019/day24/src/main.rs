use std::collections::HashSet;
use std::fs;

mod grids;
mod grids2;

/// 5×5 bug grid, row-major; index r*5+c holds 1 for a bug, 0 for empty.
type Grid = [u8; 25];

fn parse(text: &str) -> Grid {
    let mut g = [0u8; 25];
    let mut i = 0;
    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        assert_eq!(line.len(), 5, "bad grid row {line:?}");
        for (c, ch) in line.chars().enumerate() {
            g[i] = u8::from(ch == '#');
            i += 1;
        }
    }
    assert_eq!(i, 25, "grid must have 5 rows of 5 tiles");
    g
}

fn step(g: &Grid) -> Grid {
    let mut next = [0u8; 25];
    for r in 0..5 {
        for c in 0..5 {
            let i = r * 5 + c;
            // Missing off-grid tiles count as empty space.
            let mut adj = 0;
            if r > 0 {
                adj += g[i - 5];
            }
            if r < 4 {
                adj += g[i + 5];
            }
            if c > 0 {
                adj += g[i - 1];
            }
            if c < 4 {
                adj += g[i + 1];
            }
            next[i] = match g[i] {
                1 => u8::from(adj == 1), // dies unless exactly one neighbor
                _ => u8::from(adj == 1 || adj == 2), // infested with one or two
            };
        }
    }
    next
}

/// Row-major tiles read as an increasing-power-of-two bit number.
fn rating(g: &Grid) -> u64 {
    g.iter()
        .enumerate()
        .filter(|(_, b)| **b == 1)
        .map(|(i, _)| 1u64 << i)
        .sum()
}

/// One tile of the recursive fractal: a 5×5 grid where index 12 is the permanent
/// center hole (always empty). Keyed by depth level; positive levels nest inside
/// holes, negative levels extend past the outer edge.
type Fractal = std::collections::HashMap<i32, Grid>;

fn get(levels: &Fractal, d: i32, r: usize, c: usize) -> u8 {
    levels.get(&d).map_or(0, |g| g[r * 5 + c])
}

/// Orthogonal neighbors of tile (d, r, c), excluding the center hole. Per the
/// statement: border tiles gain one neighbor in the containing grid's matching
/// edge tile, and the four tiles beside the hole see the sub-grid's five-tile
/// ring strip on their side.
fn neighbors(d: i32, r: usize, c: usize) -> Vec<(i32, usize, usize)> {
    let mut out = Vec::new();
    if r > 0 {
        out.push((d, r - 1, c));
    }
    if r < 4 {
        out.push((d, r + 1, c));
    }
    if c > 0 {
        out.push((d, r, c - 1));
    }
    if c < 4 {
        out.push((d, r, c + 1));
    }
    // Corner tiles border two levels at once; each matching side contributes one.
    if r == 0 {
        out.push((d - 1, 1, 2));
    }
    if r == 4 {
        out.push((d - 1, 3, 2));
    }
    if c == 0 {
        out.push((d - 1, 2, 1));
    }
    if c == 4 {
        out.push((d - 1, 2, 3));
    }
    match (r, c) {
        (1, 2) => for cc in 0..5 {
            out.push((d + 1, 0, cc));
        },
        (3, 2) => for cc in 0..5 {
            out.push((d + 1, 4, cc));
        },
        (2, 1) => for rr in 0..5 {
            out.push((d + 1, rr, 0));
        },
        (2, 3) => for rr in 0..5 {
            out.push((d + 1, rr, 4));
        },
        _ => {}
    }
    out.retain(|(_, rr, cc)| !(*rr == 2 && *cc == 2));
    out
}

fn adj_count(levels: &Fractal, d: i32, r: usize, c: usize) -> u8 {
    neighbors(d, r, c)
        .into_iter()
        .filter(|&(dd, rr, cc)| get(levels, dd, rr, cc) == 1)
        .count() as u8
}

/// Simultaneously advance every active level plus the (initially empty) levels
/// just beyond its edges, so activity can seed new recursion levels. Levels are
/// never pruned: a quiet level can be re-infested by a neighbour later. After
/// t minutes the active depths span at most [-t, t], which stays tiny.
fn step_fractal(levels: &mut Fractal) {
    let mut depths: Vec<i32> = levels.keys().copied().collect();
    let mut spawned = Vec::new();
    for &d in &depths {
        spawned.push(d - 1);
        spawned.push(d + 1);
    }
    depths.extend(spawned);
    depths.sort_unstable();
    depths.dedup();
    let mut next = Fractal::new();
    for d in depths {
        let g = levels.get(&d).copied().unwrap_or([0u8; 25]);
        let mut ng = [0u8; 25];
        for r in 0..5 {
            for c in 0..5 {
                if r == 2 && c == 2 {
                    continue; // hole stays empty forever
                }
                let adj = adj_count(levels, d, r, c);
                ng[r * 5 + c] = match g[r * 5 + c] {
                    1 => u8::from(adj == 1),
                    _ => u8::from(adj == 1 || adj == 2),
                };
            }
        }
        next.insert(d, ng);
    }
    *levels = next;
}

fn fractal_total(levels: &Fractal) -> i64 {
    levels.values().map(|g| g.iter().filter(|&&b| b == 1).count() as i64).sum()
}

fn part_b(prog: &str, minutes: u32) -> i64 {
    let mut start = parse(prog);
    start[12] = 0; // scanned center is a hole (input already shows '.')
    let mut levels = Fractal::new();
    levels.insert(0, start);
    for _ in 0..minutes {
        step_fractal(&mut levels);
    }
    fractal_total(&levels)
}

fn part_a(prog: &str) -> Option<u64> {
    let start = parse(prog);
    let mut seen: HashSet<Grid> = HashSet::new();
    seen.insert(start);
    let mut cur = start;
    for _ in 0..1_000_000 {
        cur = step(&cur);
        if !seen.insert(cur) {
            return Some(rating(&cur));
        }
    }
    None
}

fn load_input() -> String {
    for base in [std::env::current_dir().unwrap(), std::path::Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()] {
        let p = base.join("input.txt");
        if p.is_file() {
            return fs::read_to_string(p).expect("read input.txt");
        }
    }
    panic!("input.txt not found (cwd or manifest dir)");
}

fn main() {
    let prog = load_input();
    match part_a(&prog) {
        Some(r) => println!("Part A (first repeated layout's biodiversity rating): {r}"),
        None => println!("Part A: no repeated layout found"),
    }
    println!("Part B (bugs alive after 200 minutes): {}", part_b(&prog, 200));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_minute_frames() {
        let frames = [grids::EX_MIN1, grids::EX_MIN2, grids::EX_MIN3, grids::EX_MIN4];
        let mut cur = parse(grids::EX_INITIAL);
        for (n, want) in frames.iter().enumerate() {
            cur = step(&cur);
            assert_eq!(cur, parse(want), "minute {}", n + 1);
        }
    }

    #[test]
    fn example_first_repeat_rating() {
        let mut seen: HashSet<Grid> = HashSet::new();
        seen.insert(parse(grids::EX_INITIAL));
        let mut cur = parse(grids::EX_INITIAL);
        let mut repeated = None;
        for _ in 0..1_000_000 {
            cur = step(&cur);
            if !seen.insert(cur) {
                repeated = Some(cur);
                break;
            }
        }
        let repeated = repeated.expect("example repeats");
        assert_eq!(repeated, parse(grids::EX_REPEAT), "first repeated layout");
        assert_eq!(rating(&repeated), grids::EX_RATING);
    }

    /// Statement diagram coordinate mapping: numeric labels live on level -1,
    /// letters on level 0 (index = letter - 'A').
    fn tile_at(label: &str) -> (i32, usize, usize) {
        if label.as_bytes()[0].is_ascii_digit() {
            let n: i32 = label.parse().expect("digit label");
            return (-1, ((n - 1) / 5) as usize, ((n - 1) % 5) as usize);
        }
        let k = (label.as_bytes()[0] - b'A') as usize;
        (0, k / 5, k % 5)
    }

    #[test]
    fn statement_adjacency_examples() {
        let cases: &[(&str, &[&str])] = &[
            ("19", &["14", "18", "20", "24"]),
            ("G", &["B", "F", "H", "L"]),
            ("D", &["8", "C", "E", "I"]),
            ("E", &["8", "D", "14", "J"]),
            ("14", &["9", "E", "J", "O", "T", "Y", "15", "19"]),
            ("N", &["I", "O", "S"]), // plus five level-1 tiles, checked separately
        ];
        for &(tile, want) in cases {
            let origin = tile_at(tile);
            let got: std::collections::HashSet<_> =
                neighbors(origin.0, origin.1, origin.2).into_iter().collect();
            let expected: std::collections::HashSet<_> =
                want.iter().map(|l| tile_at(l)).collect();
            let extra: Vec<_> = got.difference(&expected).copied().collect();
            let missing: Vec<_> = expected.difference(&got).copied().collect();
            if tile == "N" {
                // The five "?" sub-grid tiles are level 1's far column.
                let want_extra: std::collections::HashSet<_> =
                    (0..5).map(|rr| (1, rr, 4)).collect();
                assert_eq!(got.difference(&expected).copied().collect::<std::collections::HashSet<_>>(), want_extra, "tile {tile} extras");
                assert!(missing.is_empty(), "tile {tile} missing {missing:?}");
            } else {
                assert!(extra.is_empty(), "tile {tile} extra {extra:?}");
                assert!(missing.is_empty(), "tile {tile} missing {missing:?}");
            }
        }
    }

    #[test]
    fn example_part_two_total_and_frames() {
        let mut levels = Fractal::new();
        let mut start = parse(grids2::EX2_INITIAL);
        start[12] = 0;
        levels.insert(0, start);
        for _ in 0..grids2::EX2_MINUTES {
            step_fractal(&mut levels);
        }
        assert_eq!(fractal_total(&levels), grids2::EX2_TOTAL);
        let frames: [(i32, &str); 11] = [
            (-5, grids2::EX2_DM5),
            (-4, grids2::EX2_DM4),
            (-3, grids2::EX2_DM3),
            (-2, grids2::EX2_DM2),
            (-1, grids2::EX2_DM1),
            (0, grids2::EX2_DP0),
            (1, grids2::EX2_DP1),
            (2, grids2::EX2_DP2),
            (3, grids2::EX2_DP3),
            (4, grids2::EX2_DP4),
            (5, grids2::EX2_DP5),
        ];
        for (d, want) in frames {
            let got = levels.get(&d).copied().unwrap_or([0u8; 25]);
            if got != parse(want) {
                println!("depth {d} MISMATCH:\ngot:\n{}\nwant:\n{}", fmt(&got), want.replace('?', "."));
            }
            assert_eq!(got, parse(want), "depth {d} after {} minutes", grids2::EX2_MINUTES);
        }
    }

    fn fmt(g: &Grid) -> String {
        (0..5)
            .map(|r| (0..5).map(|c| if g[r * 5 + c] == 1 { '#' } else { '.' }).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}