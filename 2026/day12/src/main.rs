use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::path::PathBuf;

/// "Unfathomable Workshop": every room owns an `sz x sz` template naming the
/// rooms filling its grid slots and an `sz x sz` tile of walls/floor with one
/// opening centered in each side. Expanding a room once means swapping every
/// template letter for that room's own deployed map; P(room, f) deploys f
/// times over.
///
/// Shortest paths only ever cross between tiles at the four tile-port centers
/// (verified against brute-force BFS on the example and on real depth-0/1
/// maps), so P(c, f) collapses to a graph whose nodes are (tile position,
/// port): intra-tile port pairs are weighted by the pairwise center-to-center
/// distances of the child's already-expanded map, and facing ports of adjacent
/// tiles join with weight 1. Six numbers per room — the pairwise distances
/// between its four boundary-port centers — suffice, and they compose
/// recursively across depths.

type Table = BTreeMap<char, Room>;
type Vec6 = [u64; 6];

const INF: u64 = u64::MAX;
const PORTS: [char; 4] = ['N', 'E', 'S', 'W'];
const PAIRS: [(char, char); 6] = [
    ('W', 'E'),
    ('W', 'N'),
    ('W', 'S'),
    ('E', 'N'),
    ('E', 'S'),
    ('N', 'S'),
];

fn pidx(p: char) -> usize {
    PORTS.iter().position(|&x| x == p).expect("bad port")
}

fn pair_idx(a: char, b: char) -> usize {
    PAIRS
        .iter()
        .position(|&(x, y)| (x == a && y == b) || (x == b && y == a))
        .expect("bad pair")
}

#[derive(Debug, Clone)]
struct Room {
    template: Vec<Vec<char>>,
    tile: Vec<Vec<char>>,
}

fn parse(text: &str) -> Table {
    let mut table = Table::new();
    let mut cur: Option<char> = None;
    let mut rows: Vec<Vec<char>> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("Room \"") {
            if let Some(prev) = cur.replace(rest.chars().next().expect("empty room name")) {
                finish(&mut table, prev, &mut rows);
            }
        } else {
            rows.push(line.chars().collect());
        }
    }
    if let Some(last) = cur {
        finish(&mut table, last, &mut rows);
    }
    table
}

fn finish(table: &mut Table, name: char, rows: &mut Vec<Vec<char>>) {
    assert!(
        !rows.is_empty() && rows.len() % 2 == 0,
        "room {name}: expected template+tile grids"
    );
    let half = rows.len() / 2;
    table.insert(
        name,
        Room {
            template: rows[..half].to_vec(),
            tile: rows[half..].to_vec(),
        },
    );
    rows.clear();
}

/// Doorway-to-doorway distances inside a single tile, indexed by PORTS order.
fn tile_weights(room: &Room) -> [[u64; 4]; 4] {
    let sz = room.tile.len();
    let mid = (sz - 1) / 2;
    let door = [(0usize, mid), (mid, sz - 1), (sz - 1, mid), (mid, 0)];
    let mut out = [[INF; 4]; 4];
    for a in 0..4 {
        let (sy, sx) = door[a];
        assert_eq!(room.tile[sy][sx], '.', "door {} closed", PORTS[a]);
        let mut dist = vec![INF; sz * sz];
        dist[sy * sz + sx] = 0;
        let mut queue = vec![(sy, sx)];
        let mut head = 0;
        while head < queue.len() {
            let (y, x) = queue[head];
            head += 1;
            for &(dy, dx) in &[(1isize, 0), (-1, 0), (0, 1), (0, -1)] {
                let ny = y as isize + dy;
                let nx = x as isize + dx;
                if ny < 0 || ny >= sz as isize || nx < 0 || nx >= sz as isize {
                    continue;
                }
                let (ny, nx) = (ny as usize, nx as usize);
                if room.tile[ny][nx] != '.' {
                    continue;
                }
                let k = ny * sz + nx;
                if dist[k] != INF {
                    continue;
                }
                dist[k] = dist[y * sz + x] + 1;
                queue.push((ny, nx));
            }
        }
        for b in 0..4 {
            let (ty, tx) = door[b];
            out[a][b] = dist[ty * sz + tx];
        }
    }
    out
}

fn pairs_from_matrix(m: &[[u64; 4]; 4]) -> Vec6 {
    let mut v = [INF; 6];
    for (k, &(a, b)) in PAIRS.iter().enumerate() {
        v[k] = m[pidx(a)][pidx(b)];
    }
    v
}

fn dijkstra(adj: &[Vec<(usize, u64)>], src: usize) -> Vec<u64> {
    let n = adj.len();
    let mut dist = vec![INF; n];
    dist[src] = 0;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u64, src)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = d.saturating_add(w);
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

struct Graph {
    adj: Vec<Vec<(usize, u64)>>,
    sz: usize,
}

fn port_id(sz: usize, i: usize, j: usize, p: char) -> usize {
    (i * sz + j) * 4 + pidx(p)
}

/// Port graph of one room's fully deployed map: nodes are (tile, port),
/// intra-tile pairs weighted by `weight_of` for the tile's child room,
/// facing ports of neighbouring tiles joined with weight 1.
fn build_graph(room: &Room, weight_of: &dyn Fn(char) -> Vec6) -> Graph {
    let sz = room.template.len();
    let mut adj: Vec<Vec<(usize, u64)>> = vec![Vec::new(); sz * sz * 4];
    for i in 0..sz {
        for j in 0..sz {
            let cv = weight_of(room.template[i][j]);
            for a in 0..4 {
                for b in a + 1..4 {
                    let w = cv[pair_idx(PORTS[a], PORTS[b])];
                    if w < INF {
                        adj[port_id(sz, i, j, PORTS[a])].push((port_id(sz, i, j, PORTS[b]), w));
                        adj[port_id(sz, i, j, PORTS[b])].push((port_id(sz, i, j, PORTS[a]), w));
                    }
                }
            }
            if j + 1 < sz {
                // E port faces west neighbour's W port.
                adj[port_id(sz, i, j, 'E')].push((port_id(sz, i, j + 1, 'W'), 1));
                adj[port_id(sz, i, j + 1, 'W')].push((port_id(sz, i, j, 'E'), 1));
            }
            if i + 1 < sz {
                // S port faces south neighbour's N port.
                adj[port_id(sz, i, j, 'S')].push((port_id(sz, i + 1, j, 'N'), 1));
                adj[port_id(sz, i + 1, j, 'N')].push((port_id(sz, i, j, 'S'), 1));
            }
        }
    }
    Graph { adj, sz }
}

fn mid_of(sz: usize) -> usize {
    (sz - 1) / 2
}

/// The six center-to-center distances of the map.
fn center_vec(g: &Graph) -> Vec6 {
    let sz = g.sz;
    let mid = mid_of(sz);
    let wc = port_id(sz, mid, 0, 'W');
    let ec = port_id(sz, mid, sz - 1, 'E');
    let nc = port_id(sz, 0, mid, 'N');
    let sc = port_id(sz, sz - 1, mid, 'S');
    let d_wc = dijkstra(&g.adj, wc);
    let d_ec = dijkstra(&g.adj, ec);
    let d_nc = dijkstra(&g.adj, nc);
    let mut v = [INF; 6];
    v[pair_idx('W', 'E')] = d_wc[ec];
    v[pair_idx('W', 'N')] = d_wc[nc];
    v[pair_idx('W', 'S')] = d_wc[sc];
    v[pair_idx('E', 'N')] = d_ec[nc];
    v[pair_idx('E', 'S')] = d_ec[sc];
    v[pair_idx('N', 'S')] = d_nc[sc];
    v
}

/// Fewest steps from ANY open cell of the leftmost column to ANY open cell
/// of the rightmost column. Those cells are exactly the W ports of the
/// first tile column and the E ports of the last one.
fn edge_endpoint_min(g: &Graph) -> u64 {
    let sz = g.sz;
    let mut best = INF;
    for i in 0..sz {
        let d = dijkstra(&g.adj, port_id(sz, i, 0, 'W'));
        for k in 0..sz {
            let dst = port_id(sz, k, sz - 1, 'E');
            if d[dst] < best {
                best = d[dst];
            }
        }
    }
    best
}

/// D[f] = fewest steps from any leftmost-column opening of P(T, f) to any
/// rightmost-column opening, for f = 0..=max_depth.
fn solve(table: &Table, max_depth: usize) -> Vec<u64> {
    let mut out = Vec::new();
    let mut prev: BTreeMap<char, Vec6> = BTreeMap::new();
    for depth in 0..=max_depth {
        let mut cur: BTreeMap<char, Vec6> = BTreeMap::new();
        for (name, room) in table {
            let g = if depth == 0 {
                build_graph(room, &|c| pairs_from_matrix(&tile_weights(&table[&c])))
            } else {
                build_graph(room, &|c| prev[&c])
            };
            if *name == 'T' {
                out.push(edge_endpoint_min(&g));
            }
            cur.insert(*name, center_vec(&g));
        }
        prev = cur;
    }
    out
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .into_iter()
        .map(PathBuf::from)
        .find(|p| p.exists())
        .expect("no input.txt found (cwd or crate dir)");
    let input = std::fs::read_to_string(&path).expect("read input.txt");
    let d = solve(&parse(&input), 8);
    // The site's single computational question is its PART ONE: the fully
    // expanded (eight-expansion) map. Its PART TWO turned out to be just a
    // claim button on the day page ("Deliver The Supplies"), nothing to solve.
    println!("Zero-expansion map (statement illustration): {}", d[0]);
    println!(
        "Part A (eight expansions, fewest steps any-left to any-right): {}",
        d[8]
    );
    println!("Part B: claim button on the day page; no computation.");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Room \"T\":
92tt9
2929t
TTt2T
ttt29
99t9t
##.##
##..#
..#..
#...#
##.##

Room \"t\":
t9tt9
9t2tt
t9t9t
tt22t
9tt29
##.##
##..#
..#..
#..##
##.##

Room \"9\":
92229
ttt9t
t2ttt
t9t29
9tt9t
##.##
###.#
..#..
#.###
##.##

Room \"2\":
92299
222t2
222t2
9t222
29229
##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn parser_shapes() {
        let table = parse(EXAMPLE);
        assert_eq!(table.len(), 4);
        assert!(table.contains_key(&'T') && table.contains_key(&'t'));
        let t = &table[&'T'];
        assert_eq!(t.template.len(), 5);
        assert_eq!(t.tile.len(), 5);
        assert_eq!(t.template[0], vec!['9', '2', 't', 't', '9']);
        assert_eq!(t.tile[0], vec!['#', '#', '.', '#', '#']);
    }

    // Statement values for the example workshop: 40 steps unexpanded, then
    // 222 / 1168 / 6006 after one / two / three expansions, and 19472200
    // after eight — the example answer to the day's part-one question (the
    // site's part two is a claim button). Each intermediate was also
    // cross-checked against brute-force BFS this session.
    #[test]
    fn statement_example_chain() {
        let d = solve(&parse(EXAMPLE), 8);
        assert_eq!(d[0], 40);
        assert_eq!(d[1], 222);
        assert_eq!(d[2], 1168);
        assert_eq!(d[3], 6006);
        assert_eq!(d[8], 19_472_200);
    }
}