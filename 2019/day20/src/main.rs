use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

/// A two-cell portal glyph: two orthogonally adjacent uppercase letters
/// (horizontal pair or vertical pair) sharing one label.
struct Glyph {
    label: String,
    cells: [(usize, usize); 2],
}

/// Split raw text into a rectangular char grid (rows padded with spaces).
fn parse_maze(text: &str) -> Vec<Vec<char>> {
    let rows: Vec<Vec<char>> = text.lines().map(|l| l.chars().collect()).collect();
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    rows.into_iter().map(|mut r| {
        r.resize(w, ' ');
        r
    })
    .collect()
}

/// Locate every portal glyph in the grid. Letters come in isolated pairs
/// that are side by side horizontally or vertically; anything else is a
/// malformed maze.
fn find_glyphs(grid: &[Vec<char>]) -> Vec<Glyph> {
    if grid.is_empty() {
        return Vec::new();
    }
    let (h, w) = (grid.len(), grid[0].len());
    let mut used = vec![false; h * w];
    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if !grid[y][x].is_uppercase() || used[y * w + x] {
                continue;
            }
            let right = x + 1 < w && grid[y][x + 1].is_uppercase();
            let down = y + 1 < h && grid[y + 1][x].is_uppercase();
            assert!(!(right && down), "L-shaped letter run at ({x}, {y})");
            let (label, cells) = if right {
                used[y * w + x + 1] = true;
                (
                    format!("{}{}", grid[y][x], grid[y][x + 1]),
                    [(x, y), (x + 1, y)],
                )
            } else if down {
                used[(y + 1) * w + x] = true;
                (
                    format!("{}{}", grid[y][x], grid[y + 1][x]),
                    [(x, y), (x, y + 1)],
                )
            } else {
                panic!("lonely letter '{}' at ({x}, {y})", grid[y][x]);
            };
            used[y * w + x] = true;
            out.push(Glyph { label, cells });
        }
    }
    out
}

/// Minimum number of steps from the open tile next to AA to the open tile
/// next to ZZ, or None when unreachable. Walking moves between
/// orthogonally adjacent '.' tiles; while standing on a '.' tile next to a
/// portal glyph, a single step warps to an open tile ('.') next to the
/// other glyph carrying the same label.
fn shortest_path(grid: &[Vec<char>]) -> Option<usize> {
    let glyphs = find_glyphs(grid);
    let mut by_label: HashMap<&str, Vec<&Glyph>> = HashMap::new();
    for g in &glyphs {
        by_label.entry(&g.label).or_default().push(g);
    }
    let endpoint = |name: &str| -> &Glyph {
        let gs = by_label
            .get(name)
            .unwrap_or_else(|| panic!("maze has no {name} glyph"));
        assert_eq!(gs.len(), 1, "{name} should be a single glyph");
        gs[0]
    };
    let aa = endpoint("AA");
    let zz = endpoint("ZZ");

    // One graph node per open tile.
    let (h, w) = (grid.len(), grid[0].len());
    let mut ids: HashMap<(usize, usize), usize> = HashMap::new();
    for y in 0..h {
        for x in 0..w {
            if grid[y][x] == '.' {
                let n = ids.len();
                ids.insert((x, y), n);
            }
        }
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];
    let id_at = |x: isize, y: isize| -> Option<usize> {
        if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
            return None;
        }
        if grid[y as usize][x as usize] != '.' {
            return None;
        }
        ids.get(&(x as usize, y as usize)).copied()
    };

    // Walk edges between adjacent open tiles (each pair added once).
    for y in 0..h {
        for x in 0..w {
            if grid[y][x] != '.' {
                continue;
            }
            let a = ids[&(x, y)];
            for &(dx, dy) in &[(1, 0), (0, 1)] {
                if let Some(b) = id_at(x as isize + dx, y as isize + dy) {
                    adj[a].push(b);
                    adj[b].push(a);
                }
            }
        }
    }

    // The open tiles orthogonally adjacent to a glyph's cells.
    let neighborhood = |g: &Glyph| -> Vec<usize> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for &(cx, cy) in &g.cells {
            for &(dx, dy) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(id) = id_at(cx as isize + dx, cy as isize + dy) {
                    if seen.insert(id) {
                        out.push(id);
                    }
                }
            }
        }
        out
    };

    // Portal jumps connect the neighborhoods of a label's two glyphs.
    for (label, gs) in &by_label {
        match gs.len() {
            1 => assert!(
                *label == "AA" || *label == "ZZ",
                "label {label} appears only once"
            ),
            2 => {
                let (na, nb) = (neighborhood(gs[0]), neighborhood(gs[1]));
                for &a in &na {
                    for &b in &nb {
                        adj[a].push(b);
                        adj[b].push(a);
                    }
                }
            }
            n => panic!("label {label} appears {n} times"),
        }
    }

    // BFS outward from every open tile next to AA; first ZZ-adjacent tile
    // popped is the answer.
    let goals: HashSet<usize> = neighborhood(zz).into_iter().collect();
    let mut dist = vec![usize::MAX; adj.len()];
    let mut q = VecDeque::new();
    for s in neighborhood(aa) {
        dist[s] = 0;
        q.push_back(s);
    }
    while let Some(u) = q.pop_front() {
        if goals.contains(&u) {
            return Some(dist[u]);
        }
        for &v in &adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    None
}

/// Maximum recursion depth considered for part two. Far beyond any depth a
/// shortest path could reasonably use; keeps the otherwise-unbounded search
/// finite when no surface route exists.
const MAX_RECURSION_DEPTH: usize = 1000;

/// Part Two variant of the maze search: each portal pair physically links a
/// smaller copy of the maze to a larger one. Each glyph pair gets an inner
/// end (midpoint nearer the maze center) and an outer end; entering through
/// the inner end drops you one level deeper into the nested copy, entering
/// through the outer end lifts you one level outward. Arriving portals put
/// you on an open tile next to the paired glyph. At the outermost level
/// (0) only AA starts and ZZ ends; climbing outward past level 0 is not
/// possible, so outer-end portals there are inert.
fn recursive_shortest_path(grid: &[Vec<char>], max_level: usize) -> Option<usize> {
    let glyphs = find_glyphs(grid);
    let mut by_label: HashMap<&str, Vec<&Glyph>> = HashMap::new();
    for g in &glyphs {
        by_label.entry(&g.label).or_default().push(g);
    }
    let endpoint = |name: &str| -> &Glyph {
        let gs = by_label
            .get(name)
            .unwrap_or_else(|| panic!("maze has no {name} glyph"));
        assert_eq!(gs.len(), 1, "{name} should be a single glyph");
        gs[0]
    };
    let aa = endpoint("AA");
    let zz = endpoint("ZZ");

    // One graph node per open tile (same as the flat solver).
    let (h, w) = (grid.len(), grid[0].len());
    let mut ids: HashMap<(usize, usize), usize> = HashMap::new();
    for y in 0..h {
        for x in 0..w {
            if grid[y][x] == '.' {
                let n = ids.len();
                ids.insert((x, y), n);
            }
        }
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];
    let id_at = |x: isize, y: isize| -> Option<usize> {
        if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
            return None;
        }
        if grid[y as usize][x as usize] != '.' {
            return None;
        }
        ids.get(&(x as usize, y as usize)).copied()
    };
    for y in 0..h {
        for x in 0..w {
            if grid[y][x] != '.' {
                continue;
            }
            let a = ids[&(x, y)];
            for &(dx, dy) in &[(1, 0), (0, 1)] {
                if let Some(b) = id_at(x as isize + dx, y as isize + dy) {
                    adj[a].push(b);
                    adj[b].push(a);
                }
            }
        }
    }
    let neighborhood = |g: &Glyph| -> Vec<usize> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for &(cx, cy) in &g.cells {
            for &(dx, dy) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(id) = id_at(cx as isize + dx, cy as isize + dy) {
                    if seen.insert(id) {
                        out.push(id);
                    }
                }
            }
        }
        out
    };

    // Portal jumps keyed on which end of the pair you enter through.
    let cx = w as f64 / 2.0;
    let cy = h as f64 / 2.0;
    let mid_dist = |g: &Glyph| {
        let mx = (g.cells[0].0 + g.cells[1].0) as f64 / 2.0;
        let my = (g.cells[0].1 + g.cells[1].1) as f64 / 2.0;
        ((mx - cx).powi(2) + (my - cy).powi(2)).sqrt()
    };
    let mut jumps: Vec<Vec<(usize, i32)>> = vec![Vec::new(); ids.len()];
    for (label, gs) in &by_label {
        match gs.len() {
            1 => assert!(
                *label == "AA" || *label == "ZZ",
                "label {label} appears only once"
            ),
            2 => {
                let (da, db) = (mid_dist(gs[0]), mid_dist(gs[1]));
                assert!(
                    (da - db).abs() > 1e-9,
                    "cannot orient portal {label}: ends equidistant from center"
                );
                let (inner, outer) = if da < db { (gs[0], gs[1]) } else { (gs[1], gs[0]) };
                let (ni, no) = (neighborhood(inner), neighborhood(outer));
                // Inner end descends, outer end ascends; the level change is
                // applied when the jump is taken.
                for &c in &ni {
                    for &d in &no {
                        jumps[c].push((d, 1));
                    }
                }
                for &c in &no {
                    for &d in &ni {
                        jumps[c].push((d, -1));
                    }
                }
            }
            n => panic!("label {label} appears {n} times"),
        }
    }

    // BFS over (open tile, level) states packed into one u64.
    let goals: HashSet<usize> = neighborhood(zz).into_iter().collect();
    let pack = |id: usize, lvl: usize| -> u64 { ((lvl as u64) << 32) | id as u64 };
    let mut dist: HashMap<u64, usize> = HashMap::new();
    let mut q: VecDeque<u64> = VecDeque::new();
    for s in neighborhood(aa) {
        dist.insert(pack(s, 0), 0);
        q.push_back(pack(s, 0));
    }
    while let Some(k) = q.pop_front() {
        let id = k as u32 as usize;
        let lvl = (k >> 32) as usize;
        let d = dist[&k];
        if lvl == 0 && goals.contains(&id) {
            return Some(d);
        }
        for &v in &adj[id] {
            let kk = pack(v, lvl);
            if !dist.contains_key(&kk) {
                dist.insert(kk, d + 1);
                q.push_back(kk);
            }
        }
        for &(dest, dl) in &jumps[id] {
            let nl = lvl as i64 + dl as i64;
            if nl < 0 || nl > max_level as i64 {
                continue;
            }
            let kk = pack(dest, nl as usize);
            if !dist.contains_key(&kk) {
                dist.insert(kk, d + 1);
                q.push_back(kk);
            }
        }
    }
    None
}

/// Part A: steps from the open tile next to AA to the open tile next to ZZ.
fn part_a(text: &str) -> Option<usize> {
    shortest_path(&parse_maze(text))
}

/// Part B: steps from AA to ZZ, both at the outermost layer of the recursive
/// maze.
fn part_b(text: &str) -> Option<usize> {
    recursive_shortest_path(&parse_maze(text), MAX_RECURSION_DEPTH)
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
    match part_a(&input) {
        Some(steps) => println!("Part A (steps from AA to ZZ): {steps}"),
        None => println!("Part A (steps from AA to ZZ): unreachable"),
    }
    match part_b(&input) {
        Some(steps) => println!("Part B (recursive AA to ZZ): {steps}"),
        None => println!("Part B (recursive AA to ZZ): unreachable"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First example map from the problem statement; flat shortest path: 23 steps.
    const SMALL_MAP: &str = r#"         A           
         A           
  #######.#########  
  #######.........#  
  #######.#######.#  
  #######.#######.#  
  #######.#######.#  
  #####  B    ###.#  
BC...##  C    ###.#  
  ##.##       ###.#  
  ##...DE  F  ###.#  
  #####    G  ###.#  
  #########.#####.#  
DE..#######...###.#  
  #.#########.###.#  
FG..#########.....#  
  ###########.#####  
             Z       
             Z       "#;

    /// Larger example map from the problem statement; flat shortest path: 58 steps.
    const LARGE_MAP: &str = r#"                   A               
                   A               
  #################.#############  
  #.#...#...................#.#.#  
  #.#.#.###.###.###.#########.#.#  
  #.#.#.......#...#.....#.#.#...#  
  #.#########.###.#####.#.#.###.#  
  #.............#.#.....#.......#  
  ###.###########.###.#####.#.#.#  
  #.....#        A   C    #.#.#.#  
  #######        S   P    #####.#  
  #.#...#                 #......VT
  #.#.#.#                 #.#####  
  #...#.#               YN....#.#  
  #.###.#                 #####.#  
DI....#.#                 #.....#  
  #####.#                 #.###.#  
ZZ......#               QG....#..AS
  ###.###                 #######  
JO..#.#.#                 #.....#  
  #.#.#.#                 ###.#.#  
  #...#..DI             BU....#..LF
  #####.#                 #.#####  
YN......#               VT..#....QG
  #.###.#                 #.###.#  
  #.#...#                 #.....#  
  ###.###    J L     J    #.#.###  
  #.....#    O F     P    #.#...#  
  #.###.#####.#.#####.#####.###.#  
  #...#.#.#...#.....#.....#.#...#  
  #.#####.###.###.#.#.#########.#  
  #...#.#.....#...#.#.#.#.....#.#  
  #.###.#####.###.###.#.#.#######  
  #.#.........#...#.............#  
  #########.###.###.#############  
           B   J   C               
           U   P   P               "#;

    /// Third example ("more interesting" one introduced with Part Two);
    /// recursive shortest path: 396 steps.
    const INTERESTING_MAP: &str = r#"             Z L X W       C                 
             Z P Q B       K                 
  ###########.#.#.#.#######.###############  
  #...#.......#.#.......#.#.......#.#.#...#  
  ###.#.#.#.#.#.#.#.###.#.#.#######.#.#.###  
  #.#...#.#.#...#.#.#...#...#...#.#.......#  
  #.###.#######.###.###.#.###.###.#.#######  
  #...#.......#.#...#...#.............#...#  
  #.#########.#######.#.#######.#######.###  
  #...#.#    F       R I       Z    #.#.#.#  
  #.###.#    D       E C       H    #.#.#.#  
  #.#...#                           #...#.#  
  #.###.#                           #.###.#  
  #.#....OA                       WB..#.#..ZH
  #.###.#                           #.#.#.#  
CJ......#                           #.....#  
  #######                           #######  
  #.#....CK                         #......IC
  #.###.#                           #.###.#  
  #.....#                           #...#.#  
  ###.###                           #.#.#.#  
XF....#.#                         RF..#.#.#  
  #####.#                           #######  
  #......CJ                       NM..#...#  
  ###.#.#                           #.###.#  
RE....#.#                           #......RF
  ###.###        X   X       L      #.#.#.#  
  #.....#        F   Q       P      #.#.#.#  
  ###.###########.###.#######.#########.###  
  #.....#...#.....#.......#...#.....#.#...#  
  #####.#.###.#######.#######.###.###.#.#.#  
  #.......#.......#.#.#.#.#...#...#...#.#.#  
  #####.###.#####.#.#.#.#.###.###.#.###.###  
  #.......#.....#.#...#...............#...#  
  #############.#.#.###.###################  
               A O F   N                     
               A A D   M                     "#;

    #[test]
    fn small_map_flat_takes_23_steps() {
        assert_eq!(part_a(SMALL_MAP), Some(23));
    }

    #[test]
    fn large_map_flat_takes_58_steps() {
        assert_eq!(part_a(LARGE_MAP), Some(58));
    }

    #[test]
    fn small_map_recursive_is_the_loop_around_at_26() {
        // With recursion the portal route dives away from the surface; the
        // statement says the shortest path is now the loop around the right
        // side, which is the portal-free route of 26 steps.
        assert_eq!(part_b(SMALL_MAP), Some(26));
    }

    #[test]
    fn large_map_has_no_recursive_route_to_zz() {
        assert_eq!(part_b(LARGE_MAP), None);
    }

    #[test]
    fn interesting_map_recursive_takes_396_steps() {
        assert_eq!(part_b(INTERESTING_MAP), Some(396));
    }
}
