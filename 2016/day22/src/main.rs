//! AoC 2016 Day 22: Grid Computing.
//!
//! A storage cluster arranged as a grid; each node only talks to its four
//! direct neighbours. You can read every node's `df` output and move all of
//! one node's data to an adjacent node whose free space can absorb it.
//!
//! Part One counts viable pairs (A,B): A is not empty, A != B, and A's used
//! bytes would fit inside B's free bytes — adjacency irrelevant.
//!
//! Part Two drives that machinery: bring the goal load (the node with the
//! smallest y and, among those, the highest x) onto node-x0-y0 in the fewest
//! moves. Structurally, a freshly-empty cell can only ever be a cell whose
//! load previously moved OUT into another fresh cell, so the set of cells
//! that can ever host the fresh hole is the closure from the initial empty
//! node along `used <= neighbour.size`. Once every K-cell's load fits every
//! K-cell's size (verified here), anonymous loads are interchangeable and
//! the whole search collapses to (goal_pos, hole_pos) BFS over that closure.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

/// One storage node's usage snapshot plus its grid coordinates.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    x: i64,
    y: i64,
    size: u64,
    used: u64,
    avail: u64,
}

fn unit_mult(unit: &str) -> u64 {
    match unit {
        "K" => 1024,
        "M" => 1024 * 1024,
        "G" => 1024_u64.pow(3),
        "T" => 1024_u64.pow(4),
        "P" => 1024_u64.pow(5),
        other => panic!("unknown unit {other:?}"),
    }
}

/// Parse a `Size`/`Used`/`Avail` field: `973T` scales by the unit, a bare
/// number is taken as-is (the worked examples use plain values).
fn parse_qty(tok: &str, line: &str) -> u64 {
    let digits_len = tok.chars().take_while(char::is_ascii_digit).count();
    let (digits, unit) = tok.split_at(digits_len);
    if unit.is_empty() {
        return digits
            .parse::<u64>()
            .unwrap_or_else(|_| panic!("bad quantity {tok:?} in {line:?}"));
    }
    let mult = unit_mult(unit);
    digits
        .parse::<u64>()
        .map(|v| v * mult)
        .unwrap_or_else(|_| panic!("bad quantity {tok:?} in {line:?}"))
}

/// Extract the `(x, y)` grid position from `/dev/grid/node-x3-y7`.
fn parse_coord(name: &str, line: &str) -> (i64, i64) {
    let rest = name
        .strip_prefix("/dev/grid/node-")
        .unwrap_or_else(|| panic!("not a /dev/grid/node-* name: {name:?} ({line:?})"));
    let (xs, ys) = rest
        .split_once('-')
        .unwrap_or_else(|| panic!("no x-y split in {rest:?} ({line:?})"));
    let x = xs
        .strip_prefix('x')
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or_else(|| panic!("bad x coordinate in {name:?} ({line:?})"));
    let y = ys
        .strip_prefix('y')
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or_else(|| panic!("bad y coordinate in {name:?} ({line:?})"));
    (x, y)
}

/// Parse the raw `df` transcript: skip the shell prompt and the column
/// header, then one record per node line.
fn parse_grid(input: &str) -> Vec<Node> {
    input
        .lines()
        .filter_map(|line| {
            let t: Vec<&str> = line.split_whitespace().collect();
            if t.len() < 5 || !t[0].starts_with("/dev/grid/node-x") {
                return None;
            }
            let (x, y) = parse_coord(t[0], line);
            let size = parse_qty(t[1], line);
            let used = parse_qty(t[2], line);
            let avail = parse_qty(t[3], line);
            assert_eq!(
                size,
                used + avail,
                "used+avail != size on {t:?} in {line:?}"
            );
            Some(Node { x, y, size, used, avail })
        })
        .collect()
}

/// Count ordered pairs (A,B) with A != B, A non-empty, and A.used fitting
/// into B.avail. Connectivity does not matter here.
fn viable_pairs(nodes: &[Node]) -> usize {
    let mut count = 0;
    for i in 0..nodes.len() {
        if nodes[i].used == 0 {
            continue;
        }
        for j in 0..nodes.len() {
            if i != j && nodes[j].avail >= nodes[i].used {
                count += 1;
            }
        }
    }
    count
}

/// Fewest moves to land the goal load on node-x0-y0, or `None` when the
/// grid's geometry/capacities make it unreachable.
fn fewest_steps_to_home(nodes: &[Node]) -> Option<usize> {
    let n = nodes.len();
    let mut pos: HashMap<(i64, i64), usize> = HashMap::new();
    for (i, nd) in nodes.iter().enumerate() {
        pos.insert((nd.x, nd.y), i);
    }
    let nbrs: Vec<Vec<usize>> = (0..n)
        .map(|i| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .filter_map(|(dx, dy)| pos.get(&(nodes[i].x + dx, nodes[i].y + dy)).copied())
                .collect()
        })
        .collect();

    // Exactly one node starts fully empty — it is the initial fresh hole.
    let holes: Vec<usize> = (0..n).filter(|&i| nodes[i].used == 0).collect();
    assert_eq!(holes.len(), 1, "need exactly one initially empty node");
    let h0 = holes[0];

    // Statement rule: goal = the node with the smallest y and, of those,
    // the highest x ("y=0 and the highest x").
    let top_y = nodes.iter().map(|r| r.y).min().expect("non-empty grid");
    let g0 = (0..n)
        .filter(|&i| nodes[i].y == top_y)
        .max_by_key(|&i| nodes[i].x)
        .unwrap();
    assert_ne!(g0, h0, "goal node cannot start empty");
    assert!(nodes[g0].used > 0);
    let home = pos[&(0, 0)];
    if g0 == home {
        return Some(0);
    }

    // Hole-lineage closure: c can ever be the freshly-empty node iff some
    // already-qualifying neighbour t is big enough to receive c's load.
    let mut k = vec![false; n];
    k[h0] = true;
    let mut grew = true;
    while grew {
        grew = false;
        for t in 0..n {
            if !k[t] {
                continue;
            }
            for &f in &nbrs[t] {
                if !k[f] && nodes[f].used <= nodes[t].size {
                    k[f] = true;
                    grew = true;
                }
            }
        }
    }
    assert!(k[g0], "goal load can never ride the fresh hole");

    // Identity collapse: once this holds, which specific anonymous load sits
    // where no longer matters — any circulating load fits any fresh hole.
    let (mut max_used_k, mut min_size_k) = (0u64, u64::MAX);
    for i in 0..n {
        if k[i] {
            max_used_k = max_used_k.max(nodes[i].used);
            min_size_k = min_size_k.min(nodes[i].size);
        }
    }
    assert!(
        max_used_k <= min_size_k,
        "anonymous-load interchangeability broken: max load {} > min size {}",
        max_used_k,
        min_size_k
    );

    // BFS over packed states (g,t) = (goal position, fresh-hole position).
    let inf = usize::MAX;
    let mut dist = vec![inf; n * n];
    let mut q: Vec<usize> = Vec::with_capacity(n * n);
    let s = g0 * n + h0;
    dist[s] = 0;
    q.push(s);
    let mut head = 0;
    while head < q.len() {
        let cur = q[head];
        head += 1;
        let (g, t) = (cur / n, cur % n);
        let d = dist[cur] + 1;
        for &f in &nbrs[t] {
            if !k[f] {
                continue;
            }
            // f == g: the goal itself hops into the hole, swapping places.
            // f != g: occupant f donates into the hole and becomes the hole.
            let (ng, nt) = if f == g { (t, g) } else { (g, f) };
            let nid = ng * n + nt;
            if dist[nid] == inf {
                if ng == home {
                    return Some(d);
                }
                dist[nid] = d;
                q.push(nid);
            }
        }
    }
    None
}

fn load_input() -> String {
    for base in [env::current_dir().unwrap(), PathBuf::from(env!("CARGO_MANIFEST_DIR"))] {
        let p = base.join("input.txt");
        if p.exists() {
            return fs::read_to_string(&p).expect("read input.txt");
        }
    }
    panic!("input.txt not found next to cwd or manifest dir")
}

fn main() {
    let nodes = parse_grid(&load_input());
    println!(
        "Part A (viable pairs of nodes) : {}",
        viable_pairs(&nodes)
    );
    println!(
        "Part B (moves to bring the goal data home) : {:?}",
        fewest_steps_to_home(&nodes)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROMPT: &str = "# df -h\nFilesystem          Size  Used   Avail  Use%\n";

    /// Two live rules: "The data on node A (its Used) would fit on node B
    /// (its Avail)" and "Nodes A and B are not the same node". Pair is
    /// directional — (A,B) lists a sender and a receiver.
    #[test]
    fn hand_derived_three_nodes() {
        // A: used 512, avail 512 | B: used 51, avail 973 | C: used 0, avail 1024
        let nodes = parse_grid(&format!(
            "{PROMPT}/dev/grid/node-x0-y0   1024    512    512   50%\n\
             /dev/grid/node-x1-y0   1024     51    973    5%\n\
             /dev/grid/node-x2-y0   1024      0   1024    0%"
        ));
        assert_eq!(nodes.len(), 3);
        // Sender A(512) fits B(973) and C(1024): 2
        // Sender B(51)  fits A(512) and C(1024): 2
        // C is empty — never a sender
        assert_eq!(viable_pairs(&nodes), 4);
    }

    /// Sender A (used 100) has no destination: B only has 50 free, and
    /// sender B (used 50) cannot fit A because A holds zero free bytes.
    #[test]
    fn full_node_is_dead_end() {
        let nodes = parse_grid(&format!(
            "{PROMPT}/dev/grid/node-x0-y0   100    100      0  100%\n\
             /dev/grid/node-x1-y0   100     50     50   50%"
        ));
        assert_eq!(viable_pairs(&nodes), 0);
    }

    #[test]
    fn exact_fit_boundary() {
        // A used 50 / avail 50; B used 50 / avail 50 — each fits the other
        // exactly at the boundary, both directions counted.
        let nodes = parse_grid(&format!(
            "{PROMPT}/dev/grid/node-x0-y0   100     50     50   50%\n\
             /dev/grid/node-x1-y0   100     50     50   50%"
        ));
        assert_eq!(viable_pairs(&nodes), 2);
    }

    /// Multi-digit coordinates parse intact.
    #[test]
    fn multi_digit_coords() {
        let nodes = parse_grid(&format!(
            "{PROMPT}/dev/grid/node-x10-y31   89T   67T   22T   75%\n\
             /dev/grid/node-x32-y0    89T    0T   89T    0%"
        ));
        assert_eq!((nodes[0].x, nodes[0].y), (10, 31));
        assert_eq!((nodes[1].x, nodes[1].y), (32, 0));
    }

    /// The real input contains exactly one fully empty node (used 0T) at
    /// x27-y12 — the seed of the Part Two hole lineage.
    #[test]
    fn real_input_shape() {
        let nodes = parse_grid(&super::load_input());
        assert_eq!(nodes.len(), 1015, "input minus two header lines");
        let empties: Vec<_> = nodes.iter().filter(|n| n.used == 0).collect();
        assert_eq!(empties.len(), 1);
        assert_eq!((empties[0].x, empties[0].y), (27, 12));
    }

    /// The statement's worked example, transcribed verbatim from the day
    /// page (3-wide by 3-tall; # = x0y2, _ = x1y1, G = x2y0). Its walk is
    /// printed step-by-step and ends with "after 7 steps, we've accessed
    /// the data we want".
    #[test]
    fn statement_example_reaches_home_in_seven() {
        let nodes = parse_grid(&format!(
            "{PROMPT}/dev/grid/node-x0-y0     10T    8T     2T   80%\n\
             /dev/grid/node-x0-y1     11T    6T     5T   54%\n\
             /dev/grid/node-x0-y2     32T   28T     4T   87%\n\
             /dev/grid/node-x1-y0      9T    7T     2T   77%\n\
             /dev/grid/node-x1-y1      8T    0T     8T    0%\n\
             /dev/grid/node-x1-y2     11T    7T     4T   63%\n\
             /dev/grid/node-x2-y0     10T    6T     4T   60%\n\
             /dev/grid/node-x2-y1      9T    8T     1T   88%\n\
             /dev/grid/node-x2-y2      9T    6T     3T   66%"
        ));
        assert_eq!(fewest_steps_to_home(&nodes), Some(7));
    }

    /// Minimal 2x2 (cross-checked against an independent reverse-BFS
    /// implementation, both agreeing on 2): hole diagonal to the goal,
    /// donating the home's own small load first swings the hole into line
    /// for the goal hop.
    #[test]
    fn two_by_two_is_two_moves() {
        let nodes = parse_grid(&format!(
            "{PROMPT}/dev/grid/node-x0-y0     10T    5T     5T   50%\n\
             /dev/grid/node-x1-y0     10T    6T     4T   60%\n\
             /dev/grid/node-x0-y1     10T    0T    10T    0%\n\
             /dev/grid/node-x1-y1     10T    7T     3T   70%"
        ));
        assert_eq!(fewest_steps_to_home(&nodes), Some(2));
    }

    /// 2x3 with a goal load that equals the common node size — exact-fit
    /// donations must be legal everywhere ("would fit"). Cross-checked
    /// against the independent reverse-BFS implementation (both: 8) and a
    /// hand enumeration of the state graph.
    #[test]
    fn two_by_three_exact_fit_is_eight_moves() {
        let nodes = parse_grid(&format!(
            "{PROMPT}/dev/grid/node-x0-y0     10T    3T     7T   30%\n\
             /dev/grid/node-x1-y0     10T    6T     4T   60%\n\
             /dev/grid/node-x2-y0     10T   10T     0T  100%\n\
             /dev/grid/node-x0-y1     10T    0T    10T    0%\n\
             /dev/grid/node-x1-y1     10T    5T     5T   50%\n\
             /dev/grid/node-x2-y1     10T    2T     8T   20%"
        ));
        assert_eq!(fewest_steps_to_home(&nodes), Some(8));
    }

    /// A single row can never reorder its occupants: the fixed left block
    /// blocks the goal forever, so the answer must be "impossible", not a
    /// phantom shortcut. Pins the negative path of the BFS.
    #[test]
    fn one_by_three_is_unreachable() {
        let nodes = parse_grid(&format!(
            "{PROMPT}/dev/grid/node-x0-y0     10T    4T     6T   40%\n\
             /dev/grid/node-x1-y0     10T    0T    10T    0%\n\
             /dev/grid/node-x2-y0     10T   10T     0T  100%"
        ));
        assert_eq!(fewest_steps_to_home(&nodes), None);
    }

    /// Real grid: the cross-check suite (forward BFS with exact-capacity
    /// replay AND an independent reverse BFS) agrees on 192; this pins the
    /// crate output to the submitted value.
    #[test]
    fn real_grid_is_one_hundred_ninety_two() {
        assert_eq!(
            fewest_steps_to_home(&parse_grid(&super::load_input())),
            Some(192)
        );
    }
}