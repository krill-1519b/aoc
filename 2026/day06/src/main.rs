use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;
use std::path::PathBuf;

/// Parse the instruction manual into undirected adjacency lists.
fn parse_adjacency(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (head, rest) = line.split_once('-').expect("line without dash");
        let a: u32 = head.trim().parse().expect("bad light id");
        adj.entry(a).or_default();
        if rest.trim().is_empty() {
            continue;
        }
        for t in rest.split(',') {
            let b: u32 = t.trim().parse().expect("bad light id");
            adj.get_mut(&a).unwrap().push(b);
            adj.entry(b).or_default().push(a);
        }
    }
    adj
}

fn bfs(adj: &HashMap<u32, Vec<u32>>, source: u32) -> HashMap<u32, u32> {
    let mut dist = HashMap::new();
    dist.insert(source, 0);
    let mut queue = VecDeque::new();
    queue.push_back(source);
    while let Some(u) = queue.pop_front() {
        for &v in &adj[&u] {
            if !dist.contains_key(&v) {
                dist.insert(v, dist[&u] + 1);
                queue.push_back(v);
            }
        }
    }
    dist
}

type Cell = (i64, i64);

#[allow(dead_code)] // `adj`/`h` serve the test-suite cross-checks
struct Recovery {
    adj: HashMap<u32, Vec<u32>>,
    /// Recovered lattice coordinates of every light.
    cells: HashMap<u32, Cell>,
    /// Side length in *steps*: the grid holds (w+1) x (h+1) lights.
    w: i64,
    h: i64,
}

/// Recover lattice coordinates for every light from the wiring manual alone.
///
/// The four corner lights are the only degree-2 ones. Picking one corner A
/// and its two orthogonal neighbours B, D (the third remaining corner is the
/// antipode C, found as A's farthest corner), A=(0,0), B=(w,0), D=(0,h):
///     dA - dB = 2x - w   and   dA - dD = 2y - h
/// so w = max(dA - dB), h = max(dA - dD) and every coordinate follows. Any
/// symmetry of the square (swapped axes, reflections, relabelled corner
/// pairs) leaves the centre cell fixed, so no choice above is ambiguous.
/// Returns None unless the manual really does describe a full square grid.
fn recover_grid(input: &str) -> Option<Recovery> {
    let adj = parse_adjacency(input);
    let n = adj.len();

    let corners: Vec<u32> = adj
        .iter()
        .filter(|(_, nb)| nb.len() == 2)
        .map(|(id, _)| *id)
        .collect();
    if corners.len() != 4 {
        return None;
    }

    let a = *corners.first()?;
    let da = bfs(&adj, a);
    let c = corners
        .iter()
        .copied()
        .filter(|&c| c != a)
        .max_by_key(|&c| da[&c])?;
    let others: Vec<u32> = corners.into_iter().filter(|&x| x != a && x != c).collect();
    if others.len() != 2 {
        return None;
    }
    let (b, d) = (others[0], others[1]);
    let db = bfs(&adj, b);
    let dd = bfs(&adj, d);

    let w = adj.keys().map(|&v| da[&v] as i64 - db[&v] as i64).max()?;
    let h = adj.keys().map(|&v| da[&v] as i64 - dd[&v] as i64).max()?;
    if w <= 0 || h <= 0 || w != h {
        return None;
    }

    let mut cells: HashMap<u32, Cell> = HashMap::new();
    let mut seen: HashSet<Cell> = HashSet::new();
    for (&v, _) in adj.iter() {
        let fx = w + da[&v] as i64 - db[&v] as i64;
        let fy = h + da[&v] as i64 - dd[&v] as i64;
        if fx % 2 != 0 || fy % 2 != 0 {
            return None;
        }
        let (x, y) = (fx / 2, fy / 2);
        if !(0..=w).contains(&x) || !(0..=h).contains(&y) || !seen.insert((x, y)) {
            return None;
        }
        cells.insert(v, (x, y));
    }
    // Full square: every lattice point inside the frame is occupied exactly once.
    if cells.len() != n || seen.len() != ((w + 1) * (h + 1)) as usize {
        return None;
    }
    // Every wire joins orthogonally adjacent cells.
    for (&u, nb) in adj.iter() {
        let (xu, yu) = *cells.get(&u).unwrap();
        for &v in nb {
            let (xv, yv) = *cells.get(&v).unwrap();
            let d = (xu.max(xv) - xu.min(xv)) + (yu.max(yv) - yu.min(yv));
            if d != 1 {
                return None;
            }
        }
    }

    Some(Recovery { adj, cells, w, h })
}

/// Part One: ID of the light exactly in the middle of the grid.
fn part_one_middle(input: &str) -> Option<u32> {
    let rec = recover_grid(input)?;
    let k = rec.w / 2; // odd side => unique centre at step count k
    rec.cells.iter().find(|(_, &(x, y))| x == k && y == k).map(|(&id, _)| id)
}

/// Part Two: place lights 1, 2, 3 at the three given coordinates by flipping
/// and rotating the whole grid, then report where `query` ends up.
///
/// A flip/rotation of the untangled square lattice is exactly one of the
/// eight D4 maps; each is fully determined by the image of two non-collinear
/// displacements, so the one matching both reference gaps is the answer.
fn oriented_position(
    input: &str,
    anchors: [(i64, i64); 3],
    query: u32,
) -> Option<(i64, i64)> {
    let rec = recover_grid(input)?;
    let p: [Cell; 3] = [*rec.cells.get(&1)?, *rec.cells.get(&2)?, *rec.cells.get(&3)?];
    let src = [(p[1].0 - p[0].0, p[1].1 - p[0].1), (p[2].0 - p[0].0, p[2].1 - p[0].1)];
    let dst = [
        (anchors[1].0 - anchors[0].0, anchors[1].1 - anchors[0].1),
        (anchors[2].0 - anchors[0].0, anchors[2].1 - anchors[0].1),
    ];
    let maps: [fn(Cell) -> Cell; 8] = [
        |(x, y)| (x, y),
        |(x, y)| (x, -y),
        |(x, y)| (-x, y),
        |(x, y)| (-x, -y),
        |(x, y)| (y, x),
        |(x, y)| (y, -x),
        |(x, y)| (-y, x),
        |(x, y)| (-y, -x),
    ];
    for &m in &maps {
        if m(src[0]) == dst[0] && m(src[1]) == dst[1] {
            let q = *rec.cells.get(&query)?;
            let (dx, dy) = m((q.0 - p[0].0, q.1 - p[0].1));
            return Some((anchors[0].0 + dx, anchors[0].1 + dy));
        }
    }
    None
}

fn load_input() -> String {
    for base in [PathBuf::from("."), PathBuf::from(env!("CARGO_MANIFEST_DIR"))] {
        let path = base.join("input.txt");
        if let Ok(s) = fs::read_to_string(&path) {
            return s;
        }
    }
    eprintln!("error: no input.txt found (looked in cwd and manifest dir)");
    std::process::exit(1);
}

fn main() {
    let input = load_input();
    match part_one_middle(&input) {
        Some(id) => println!("Part A (ID of the light in the middle of the grid): {id}"),
        None => {
            eprintln!("error: input does not describe a full square lighting grid");
            std::process::exit(1);
        }
    }
    // Statement-fixed anchor placement for lights 1, 2, 3.
    let anchors = [(47i64, 30), (29, 59), (56, 35)];
    match oriented_position(&input, anchors, 2026) {
        Some((x, y)) => println!(
            "Part B (coordinates of light 2026 once correctly oriented): {x},{y}"
        ),
        None => {
            eprintln!("error: anchors 1, 2, 3 are inconsistent with the wiring manual");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn statement_example_centre_is_6() {
        assert_eq!(part_one_middle(EXAMPLE), Some(6));
    }

    #[test]
    fn example_embedding_preserves_all_pairwise_distances() {
        // The recovered coordinates must be isometric: for every pair of
        // lights, Manhattan distance in the embedding equals graph distance.
        // This pins the 3x3 down up to symmetries of the square only.
        let rec = recover_grid(EXAMPLE).unwrap();
        for i in 1..=9u32 {
            let di = bfs(&rec.adj, i);
            for j in 1..=9u32 {
                let (xi, yi) = *rec.cells.get(&i).unwrap();
                let (xj, yj) = *rec.cells.get(&j).unwrap();
                let manhattan =
                    (xi.max(xj) - xi.min(xj)) + (yi.max(yj) - yi.min(yj));
                let graph = *di.get(&j).unwrap_or(&0) as i64;
                assert_eq!(
                    manhattan, graph,
                    "lights {i} and {j}: embedded {manhattan} vs graph {graph}"
                );
            }
        }
    }

    #[test]
    fn row_major_five_by_five_centre_is_13() {
        // label(row,col) = row*5+col+1; each undirected wire is listed once,
        // owned by the upper-left endpoint (right and down neighbours only).
        let mut lines = Vec::new();
        for r in 0..5 {
            for c in 0..5 {
                let id = r * 5 + c + 1;
                let mut nbrs = Vec::new();
                if c < 4 { nbrs.push((r * 5 + c + 2).to_string()); }
                if r < 4 { nbrs.push(((r + 1) * 5 + c + 1).to_string()); }
                lines.push(format!("{id}-{}", nbrs.join(",")));
            }
        }
        let input = lines.join("\n");
        assert_eq!(part_one_middle(&input), Some(13));
    }

    #[test]
    fn non_square_input_is_rejected() {
        // Two lights, no square: degrees are 1, not four 2s.
        assert_eq!(part_one_middle("1-2\n"), None);
    }

    #[test]
    fn broken_graph_is_rejected() {
        // A near-square ring with a gash: five degree-2 lights, not four.
        let input = "1-2,4\n2-3\n3-5\n4-5,7\n5-6\n6-7\n7-9\n8-9";
        assert_eq!(part_one_middle(input), None);
    }

    #[test]
    fn real_input_is_a_full_41_by_41_square_with_centre_1655() {
        let input = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt"))
            .expect("day06 input.txt missing");
        let rec = recover_grid(&input).expect("real manual must describe a full square");
        assert_eq!((rec.w, rec.h), (40, 40));
        assert_eq!(rec.cells.len(), 1681);
        assert_eq!(part_one_middle(&input), Some(1655));
    }

    #[test]
    fn statement_part_two_example_puts_light_7_at_12_22() {
        // 1 @ 11,20 ; 2 @ 10,22 ; 3 @ 12,20  =>  light 7 lands on 12,22.
        let got = oriented_position(EXAMPLE, [(11, 20), (10, 22), (12, 20)], 7);
        assert_eq!(got, Some((12, 22)));
    }

    #[test]
    fn inconsistent_anchors_have_no_flip_or_rotation() {
        // Shifting only the third anchor breaks the isometry.
        assert_eq!(oriented_position(EXAMPLE, [(11, 20), (10, 22), (12, 21)], 7), None);
    }

    #[test]
    fn part_two_real_input_light_2026() {
        let input = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt"))
            .expect("day06 input.txt missing");
        assert_eq!(
            oriented_position(&input, [(47, 30), (29, 59), (56, 35)], 2026),
            Some((42, 57))
        );
    }
}