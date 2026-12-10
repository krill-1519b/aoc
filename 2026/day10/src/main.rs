use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

/// Sentinel for "unreachable" in the cost matrix; kept low enough that sums
/// of realistic distances never wrap.
const UNREACHABLE: i64 = i64::MAX / 4;

/// Split the raw input into grid blocks separated by blank lines.
fn parse_blocks(input: &str) -> Vec<Vec<Vec<char>>> {
    let mut blocks: Vec<Vec<Vec<char>>> = Vec::new();
    let mut cur: Vec<Vec<char>> = Vec::new();
    for line in input.replace("\r\n", "\n").split('\n') {
        if line.is_empty() {
            if !cur.is_empty() {
                blocks.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(line.chars().collect());
        }
    }
    if !cur.is_empty() {
        blocks.push(cur);
    }
    blocks
}

fn find_marks(grid: &[Vec<char>]) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            match ch {
                '@' => robots.push((r, c)),
                'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }
    (robots, shelters)
}

/// Breadth-first step counts from `start` over tiles a robot may stand on
/// (`.` paths and `S` shelters); `-1` marks crystals and unreachable tiles.
fn bfs_dists(grid: &[Vec<char>], start: (usize, usize)) -> Vec<Vec<i64>> {
    let h = grid.len();
    let w = grid[0].len();
    let mut dist = vec![vec![-1i64; w]; h];
    let mut q = VecDeque::new();
    dist[start.0][start.1] = 0;
    q.push_back(start);
    while let Some((r, c)) = q.pop_front() {
        let d = dist[r][c] + 1;
        for &(dr, dc) in &[(0isize, 1isize), (0, -1), (1, 0), (-1, 0)] {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if grid[nr][nc] == '#' || dist[nr][nc] != -1 {
                continue;
            }
            dist[nr][nc] = d;
            q.push_back((nr, nc));
        }
    }
    dist
}

/// Exact minimum-cost assignment of robots (rows) to distinct shelters
/// (columns) via bitmask DP over shelter subsets; `None` when no perfect
/// robot-to-shelter assignment exists.
fn min_assignment(costs: &[Vec<i64>]) -> Option<i64> {
    let n = costs.len();
    if n == 0 {
        return Some(0);
    }
    let m = costs[0].len();
    if m < n {
        return None;
    }
    assert!(m <= 22, "shelter count {m} exceeds bitmask-DP limit");
    let full = 1usize << m;
    let mut dp = vec![UNREACHABLE; full];
    dp[0] = 0;
    for mask in 0..full {
        let cur = dp[mask];
        if cur >= UNREACHABLE {
            continue;
        }
        let k = mask.count_ones() as usize; // robot index to place next
        if k == n {
            continue;
        }
        for j in 0..m {
            if mask & (1 << j) != 0 {
                continue;
            }
            let cost = costs[k][j];
            if cost >= UNREACHABLE {
                continue;
            }
            let nm = mask | (1 << j);
            let cand = cur + cost;
            if cand < dp[nm] {
                dp[nm] = cand;
            }
        }
    }
    let mut best = UNREACHABLE;
    for mask in 0..full {
        if mask.count_ones() as usize == n && dp[mask] < best {
            best = dp[mask];
        }
    }
    if best >= UNREACHABLE {
        None
    } else {
        Some(best)
    }
}

/// Fewest instructions that place every robot of one region into its own
/// shelter: minimum sum of shortest-path distances over assignments.
fn region_minimum(grid: &[Vec<char>]) -> Option<i64> {
    let (robots, shelters) = find_marks(grid);
    if shelters.len() < robots.len() {
        return None;
    }
    let mut costs: Vec<Vec<i64>> = Vec::with_capacity(robots.len());
    for &(rr, rc) in &robots {
        let dist = bfs_dists(grid, (rr, rc));
        costs.push(
            shelters
                .iter()
                .map(|&(sr, sc)| {
                    let d = dist[sr][sc];
                    if d < 0 {
                        UNREACHABLE
                    } else {
                        d
                    }
                })
                .collect(),
        );
    }
    min_assignment(&costs)
}

/// Part A: product of the per-region minima across all regions.
pub fn solve(input: &str) -> Option<i128> {
    let blocks = parse_blocks(input);
    if blocks.is_empty() {
        return None;
    }
    let mut product: i128 = 1;
    for grid in &blocks {
        product = product.checked_mul(region_minimum(grid)? as i128)?;
    }
    Some(product)
}

// ---------------------------------------------------------------------------
// Part Two: broadcast mode. Every robot receives the SAME direction each
// instruction and moves one tile if able: the target must be on the map, not
// a crystal, and not held by a robot that stays put (resolved front-to-back
// along the direction of motion, so a follower may enter the tile a leader
// vacates this very step). Breadth-first search over canonical (sorted)
// robot-position multisets finds the fewest instructions landing every robot
// on a shelter tile simultaneously.
// ---------------------------------------------------------------------------

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)]; // U D L R

struct BcastRegion {
    width: usize,
    wall: Vec<bool>,
    on_shelter: Vec<bool>,
    start: Vec<u16>, // encoded r*width+c, sorted
}

impl BcastRegion {
    fn new(grid: &[Vec<char>]) -> Option<BcastRegion> {
        let height = grid.len();
        let width = grid[0].len();
        let mut wall = vec![false; height * width];
        let mut on_shelter = vec![false; height * width];
        let mut start = Vec::new();
        for (r, row) in grid.iter().enumerate() {
            for (c, &ch) in row.iter().enumerate() {
                match ch {
                    '#' => wall[r * width + c] = true,
                    'S' => on_shelter[r * width + c] = true,
                    '@' => start.push((r * width + c) as u16),
                    '.' => {}
                    _ => return None,
                }
            }
        }
        start.sort_unstable();
        Some(BcastRegion { width, wall, on_shelter, start })
    }

    /// Apply one broadcast direction; robots that cannot move stay.
    fn step(&self, pos: &[u16], dir: usize) -> Vec<u16> {
        let (dr, dc) = DIRS[dir];
        let w = self.width as isize;
        // Front-to-back order along the direction of motion: whoever has the
        // largest projection onto (dr, dc) moves first.
        let mut order: Vec<usize> = (0..pos.len()).collect();
        order.sort_by(|&a, &b| {
            let proj = |code: u16| -> isize {
                let code = code as isize;
                (code / w) * dr + (code % w) * dc
            };
            proj(pos[b]).cmp(&proj(pos[a]))
        });
        let mut out = pos.to_vec();
        for &i in &order {
            let code = pos[i] as isize;
            let nr = code / w + dr;
            let nc = code % w + dc;
            if nr < 0 || nc < 0 || nr >= self.wall.len() as isize / w || nc >= w {
                continue;
            }
            let target = (nr * w + nc) as usize;
            if self.wall[target] {
                continue;
            }
            // Blocked iff some robot already sits on the target in `out`:
            // leaders either vacated (tile free) or stayed (tile blocked);
            // trailers geometrically cannot be ahead of us on the axis.
            // (`out` is not sorted mid-step, hence the linear scan.)
            if out.contains(&(target as u16)) {
                continue;
            }
            out[i] = target as u16;
        }
        out.sort_unstable();
        out
    }

    fn done(&self, pos: &[u16]) -> bool {
        pos.iter().all(|&p| self.on_shelter[p as usize])
    }

    /// Fewest broadcast instructions putting every robot on a shelter tile.
    fn minimum_instructions(&self) -> Option<usize> {
        if self.done(&self.start) {
            return Some(0);
        }
        let mut visited: std::collections::HashSet<Vec<u16>> =
            std::collections::HashSet::new();
        visited.insert(self.start.clone());
        let mut frontier = vec![self.start.clone()];
        let mut depth = 0usize;
        while !frontier.is_empty() {
            let mut next: Vec<Vec<u16>> = Vec::new();
            for state in &frontier {
                for dir in 0..4 {
                    let ns = self.step(state, dir);
                    if self.done(&ns) {
                        return Some(depth + 1);
                    }
                    if visited.insert(ns.clone()) {
                        next.push(ns);
                    }
                }
            }
            frontier = next;
            depth += 1;
        }
        None
    }
}

/// Part B: product of the per-region broadcast minima across all regions.
pub fn solve_broadcast(input: &str) -> Option<i128> {
    let blocks = parse_blocks(input);
    if blocks.is_empty() {
        return None;
    }
    let mut product: i128 = 1;
    for grid in &blocks {
        let region = BcastRegion::new(grid)?;
        product = product.checked_mul(region.minimum_instructions()? as i128)?;
    }
    Some(product)
}

fn load_input() -> String {
    let candidates = [
        PathBuf::from("input.txt"),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt"),
    ];
    for path in candidates {
        if let Ok(text) = fs::read_to_string(&path) {
            return text;
        }
    }
    panic!("no input.txt found (cwd or {})", env!("CARGO_MANIFEST_DIR"));
}

fn main() {
    let input = load_input();
    let answer_a = solve(&input).expect("malformed input");
    println!("Part A (product of per-region minima) : {answer_a}");
    let answer_b = solve_broadcast(&input).expect("malformed input");
    println!("Part B (product of broadcast minima) : {answer_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three example regions from the live puzzle statement, verbatim.
    const STATEMENT_EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn parses_statement_example_regions() {
        let blocks = parse_blocks(STATEMENT_EXAMPLE);
        assert_eq!(blocks.len(), 3);
        let shapes: Vec<(usize, usize)> = blocks
            .iter()
            .map(|g| (g.len(), g[0].len()))
            .collect();
        assert_eq!(shapes, vec![(7, 19), (7, 25), (9, 25)]);
        let counts: Vec<(usize, usize)> = blocks
            .iter()
            .map(|g| {
                let (r, s) = find_marks(g);
                (r.len(), s.len())
            })
            .collect();
        assert_eq!(counts, vec![(3, 3), (4, 4), (3, 3)]);
    }

    #[test]
    fn statement_example_region_answers() {
        let blocks = parse_blocks(STATEMENT_EXAMPLE);
        let mins: Vec<Option<i64>> = blocks.iter().map(|g| region_minimum(g)).collect();
        // Statement: 28, 36, 48.
        assert_eq!(mins, vec![Some(28), Some(36), Some(48)]);
    }

    #[test]
    fn statement_example_product() {
        // Statement: 28 * 36 * 48 = 48384.
        assert_eq!(solve(STATEMENT_EXAMPLE), Some(48384));
    }

    fn bcast(rows: &[&str]) -> BcastRegion {
        let grid: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
        BcastRegion::new(&grid).expect("valid region")
    }

    #[test]
    fn bcast_statement_example_minimums() {
        // Statement Part Two: regions need 21, 16 and 34 instructions;
        // product 21 * 16 * 34 = 11424.
        let blocks = parse_blocks(STATEMENT_EXAMPLE);
        let mins: Vec<Option<usize>> = blocks
            .iter()
            .map(|g| BcastRegion::new(g).unwrap().minimum_instructions())
            .collect();
        assert_eq!(mins, vec![Some(21), Some(16), Some(34)]);
        assert_eq!(solve_broadcast(STATEMENT_EXAMPLE), Some(21i128 * 16 * 34));
    }

    #[test]
    fn bcast_follower_does_not_occupy_stalled_leaders_tile() {
        // "#@@.#": leaders move as a train; when the front robot hits the
        // wall, the follower must NOT slide into its tile (two robots may
        // not share a tile). Rule-A semantics would overlap here.
        let reg = bcast(&["#####", "#@@.#", "#####"]);
        let s1 = reg.step(&reg.start, 3); // R: cols 1,2 -> cols 2,3
        assert_eq!(s1, vec![7, 8]);
        let s2 = reg.step(&s1, 3); // R: leader blocked by wall, follower blocked by leader
        assert_eq!(s2, vec![7, 8]);
    }

    #[test]
    fn bcast_parked_robot_leaves_shelter_when_it_can() {
        // Statement: "robots still follow instructions while in a shelter".
        let reg = bcast(&["#####", "#@S.#", "#####"]);
        let s1 = reg.step(&reg.start, 3); // R onto the shelter
        assert_eq!(s1, vec![7]);
        assert!(reg.done(&s1));
        let s2 = reg.step(&s1, 3); // R again: leaves the shelter for the path
        assert_eq!(s2, vec![8]);
        assert!(!reg.done(&s2));
    }

    #[test]
    fn bcast_sealed_robot_has_no_solution() {
        let reg = bcast(&["#####", "#@#S#", "#####"]);
        assert_eq!(reg.minimum_instructions(), None);
    }

    #[test]
    fn corridor_two_robots_picks_cross_assignment() {
        // R1 col1, R2 col8; shelters col4 and col7.
        // Cross (nearest-first trap avoided): R1->col4 (3) + R2->col7 (1) = 4,
        // versus R1->col7 (6) + R2->col4 (4) = 10.
        let grid = vec![
            "############".chars().collect::<Vec<_>>(),
            "#@..S..S@..#".chars().collect::<Vec<_>>(),
            "############".chars().collect::<Vec<_>>(),
        ];
        assert_eq!(region_minimum(&grid), Some(4));
    }

    #[test]
    fn crystal_wall_makes_shelter_unreachable() {
        let grid = vec![
            "#####".chars().collect::<Vec<_>>(),
            "#@#S#".chars().collect::<Vec<_>>(),
            "#####".chars().collect::<Vec<_>>(),
        ];
        assert_eq!(region_minimum(&grid), None);
    }

    #[test]
    fn surplus_shelters_take_the_cheapest_subset() {
        // One robot, two shelters at distance 3 and 4 -> pick 3.
        let grid = vec![
            "#######".chars().collect::<Vec<_>>(),
            "#@..SS#".chars().collect::<Vec<_>>(),
            "#######".chars().collect::<Vec<_>>(),
        ];
        assert_eq!(region_minimum(&grid), Some(3));
    }

    #[test]
    fn parse_rejects_nothing_but_handles_trailing_newline() {
        let blocks = parse_blocks("##\n#@\n##\n");
        assert_eq!(blocks.len(), 1);
        assert_eq!(parse_blocks("\n\n").len(), 0);
        assert_eq!(parse_blocks("").len(), 0);
    }

    /// The served input: anchors pinned from the raw bytes and an
    /// independent Node pass over the same file.
    #[test]
    fn real_input_anchors() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
        let txt = fs::read_to_string(&path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 6858, "exact byte length");
        let blocks = parse_blocks(&txt);
        assert_eq!(blocks.len(), 5, "five regions");
        let shapes: Vec<(usize, usize)> = blocks
            .iter()
            .map(|g| (g.len(), g[0].len()))
            .collect();
        assert_eq!(shapes, vec![(9, 33), (7, 73), (9, 41), (17, 49), (49, 97)]);
        let counts: Vec<(usize, usize)> = blocks
            .iter()
            .map(|g| {
                let (r, s) = find_marks(g);
                (r.len(), s.len())
            })
            .collect();
        assert_eq!(counts, vec![(4, 4), (12, 12), (5, 5), (3, 3), (2, 2)]);
        let mins: Vec<i64> = blocks
            .iter()
            .map(|g| region_minimum(g).expect("region solvable"))
            .collect();
        assert_eq!(mins, vec![56, 96, 84, 172, 624]);
        assert_eq!(solve(&txt), Some(48467607552));
    }
}