use std::collections::{BinaryHeap, HashMap, HashSet};
use std::cmp::Reverse;
use std::fs;

/// Parse the tunnel map into flat arrays: one entry per non-wall cell, with
/// precomputed neighbor indices and a class code per cell. Class codes pack
/// the cell type in the low two bits (0 passage/entrance, 1 key, 2 door) and
/// the letter index (a/A -> 0) above them.
struct Map {
    nbrs: Vec<Vec<u32>>,
    cls: Vec<u32>,
    start: u32,
    /// Bitmask of every key letter present on the map.
    goal: u32,
}

const KEY: u32 = 1;
const DOOR: u32 = 2;

fn parse(text: &str) -> Map {
    let rows: Vec<Vec<char>> = text.lines().map(|l| l.chars().collect()).collect();
    let h = rows.len();
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut grid_idx = vec![u32::MAX; h * w];
    let mut cls: Vec<u32> = Vec::new();
    let mut start = u32::MAX;
    let mut goal = 0u32;
    for (y, row) in rows.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '#' {
                continue;
            }
            let id = cls.len() as u32;
            grid_idx[y * w + x] = id;
            let code = match c {
                '@' => {
                    start = id;
                    0
                }
                'a'..='z' => {
                    let k = (c as u8 - b'a') as u32;
                    goal |= 1 << k;
                    (k << 2) | KEY
                }
                'A'..='Z' => ((c as u8 - b'A') as u32) << 2 | DOOR,
                _ => 0,
            };
            cls.push(code);
        }
    }
    let n = cls.len();
    let mut nbrs = vec![Vec::new(); n];
    for (y, row) in rows.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '#' {
                continue;
            }
            let id = grid_idx[y * w + x] as usize;
            for &(dx, dy) in &[(1isize, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                    continue;
                }
                let j = grid_idx[ny as usize * w + nx as usize];
                if j != u32::MAX {
                    nbrs[id].push(j);
                }
            }
        }
    }
    Map { nbrs, cls, start, goal }
}

/// Breadth-first search over (cell, keys-held bitmask) states. Every move
/// costs one step, doors block unless their key is held, and stepping on a
/// key adds its bit. Returns the step count when the full goal mask is first
/// reached, or None if no route collects everything.
fn shortest_all_keys(map: &Map) -> Option<u64> {
    const MASK_BITS: u32 = 26;
    let pack = |cell: u32, mask: u32| -> u64 { ((cell as u64) << MASK_BITS) | mask as u64 };
    let mut seen: HashSet<u64> = HashSet::with_capacity(1 << 20);
    assert!(seen.insert(pack(map.start, 0)));
    // Level-synchronous BFS: every state in `frontier` sits exactly `dist`
    // steps from the start, so the first goal-mask state found is optimal.
    let mut frontier = vec![(map.start, 0u32)];
    let mut dist = 0u64;
    while !frontier.is_empty() {
        let mut next: Vec<(u32, u32)> = Vec::new();
        for &(cell, mask) in &frontier {
            if mask == map.goal {
                return Some(dist);
            }
            for &j in &map.nbrs[cell as usize] {
                let code = map.cls[j as usize];
                let letter = code >> 2;
                let nmask = match code & 3 {
                    KEY => mask | (1 << letter),
                    DOOR if mask & (1 << letter) == 0 => continue,
                    _ => mask,
                };
                if seen.insert(pack(j, nmask)) {
                    next.push((j, nmask));
                }
            }
        }
        frontier = next;
        dist += 1;
    }
    None
}

// ---------------- Part Two: four robots in sealed quadrants ----------------

/// The puzzle hands us one map with a single central cross of corridors; the
/// Part Two variant puts four robots there, one per quadrant. Detect that
/// cross (`@` whose eight surrounding cells are all open) and seal it off:
/// diagonals become the four robot entrances, center and orthogonals become
/// wall. Maps that are already split (the statement's examples) pass through
/// untouched.
fn split_quadrants(text: &str) -> String {
    let rows: Vec<Vec<char>> = text.lines().map(|l| l.chars().collect()).collect();
    let widths: Vec<usize> = rows.iter().map(|r| r.len()).collect();
    let h = rows.len();
    let w = widths.iter().copied().max().unwrap_or(0);
    let mut grid = vec![vec![' '; w]; h];
    for (y, row) in rows.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            grid[y][x] = c;
        }
    }
    let mut crosses = Vec::new();
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            if grid[y][x] != '@' {
                continue;
            }
            let ok = (-1isize..=1).all(|dy| {
                (-1isize..=1).all(|dx| {
                    (dx == 0 && dy == 0)
                        || grid[(y as isize + dy) as usize][(x as isize + dx) as usize] == '.'
                })
            });
            if ok {
                crosses.push((x, y));
            }
        }
    }
    match crosses.len() {
        0 => return text.to_string(),
        1 => {}
        n => panic!("expected at most one central cross, found {n}"),
    }
    let (cx, cy) = crosses[0];
    for &(dx, dy) in &[(-1isize, -1isize), (1, -1), (-1, 1), (1, 1)] {
        grid[(cy as isize + dy) as usize][(cx as isize + dx) as usize] = '@';
    }
    for &(dx, dy) in &[(0isize, 0isize), (0, -1), (0, 1), (-1, 0), (1, 0)] {
        grid[(cy as isize + dy) as usize][(cx as isize + dx) as usize] = '#';
    }
    let mut out = String::new();
    for (y, row) in grid.iter().enumerate() {
        out.push_str(&row[..widths[y]].iter().collect::<String>());
        out.push('\n');
    }
    out
}

/// One sealed quadrant. Nodes are the entrance (node 0) and the quadrant's
/// keys sorted by letter (node j+1 <-> local key j). `mst[pos * 2^nk + S]`
/// is the minimum spanning tree weight of {pos} union the keys of subset S
/// under the static all-doors-open node metric — an admissible, consistent
/// lower bound on a robot's remaining work, since its assignment is forced
/// (components are sealed).
struct Quad {
    node_cell: Vec<u32>,
    keys: Vec<u32>,
    nk: usize,
    mst: Vec<u32>,
    /// Global letter -> bit position in this quadrant's local door mask
    /// (255 = no door of that letter lives here).
    door_bit: Vec<u8>,
}

fn prim_weight(d: &[u32], n: usize, verts: &[usize]) -> u32 {
    let mut total = 0u32;
    let mut intree = vec![false; n];
    let mut mind = vec![u32::MAX; n];
    intree[verts[0]] = true;
    for &v in verts.iter().skip(1) {
        mind[v] = d[verts[0] * n + v];
    }
    for _ in 1..verts.len() {
        let mut pick = usize::MAX;
        for &v in verts {
            if !intree[v] && (pick == usize::MAX || mind[v] < mind[pick]) {
                pick = v;
            }
        }
        total += mind[pick];
        intree[pick] = true;
        for &v in verts {
            if !intree[v] && d[pick * n + v] < mind[v] {
                mind[v] = d[pick * n + v];
            }
        }
    }
    total
}

fn build_quad(cls: &[u32], nbrs: &[Vec<u32>], cells: &[u32], entrance: u32) -> Quad {
    let mut key_cells: Vec<(u32, u32)> = cells
        .iter()
        .filter(|&&c| cls[c as usize] & 3 == KEY)
        .map(|&c| (cls[c as usize] >> 2, c))
        .collect();
    key_cells.sort();
    let keys: Vec<u32> = key_cells.iter().map(|&(l, _)| l).collect();
    let nk = keys.len();
    let mut node_cell = vec![entrance];
    node_cell.extend(key_cells.iter().map(|&(_, c)| c));
    let n = nk + 1;

    // Static distances: BFS from each node across the whole quadrant with
    // every door open and every cell walkable (neighbors never leave the
    // component, so the fill stays inside the quadrant).
    let ncells = cls.len();
    let mut stamp = vec![0u32; ncells];
    let mut dist_buf = vec![0u32; ncells];
    let mut gen = 0u32;
    let mut dist = vec![0u32; n * n];
    for u in 0..n {
        gen += 1;
        let mut frontier = vec![node_cell[u]];
        stamp[node_cell[u] as usize] = gen;
        let mut d = 0u32;
        while !frontier.is_empty() {
            let mut next = Vec::new();
            for &c in &frontier {
                for &j in &nbrs[c as usize] {
                    if stamp[j as usize] == gen {
                        continue;
                    }
                    stamp[j as usize] = gen;
                    dist_buf[j as usize] = d + 1;
                    next.push(j);
                }
            }
            frontier = next;
            d += 1;
        }
        for (v, &vc) in node_cell.iter().enumerate() {
            let dd = dist_buf[vc as usize];
            assert!(dd < u32::MAX, "quadrant is not connected");
            dist[u * n + v] = dd;
        }
    }

    // MST lower-bound table over every (position, remaining-set) pair.
    let subsets = 1usize << nk;
    let mut mst = vec![0u32; n * subsets];
    let mut verts = vec![0usize; n];
    for pos in 0..n {
        for s in 0..subsets {
            let mut k = 0;
            verts[k] = pos;
            k += 1;
            for j in 0..nk {
                // Skip the key whose node is `pos` itself: reachable queries
                // never ask for it, and Prim cannot handle a repeated vertex.
                if s & (1 << j) != 0 && j + 1 != pos {
                    verts[k] = j + 1;
                    k += 1;
                }
            }
            mst[pos * subsets + s] = prim_weight(&dist, n, &verts[..k]);
        }
    }

    let mut door_bit = vec![255u8; 26];
    let mut nb = 0u8;
    for l in 0..26u32 {
        if cells.iter().any(|&c| cls[c as usize] == (l << 2) | DOOR) {
            door_bit[l as usize] = nb;
            nb += 1;
        }
    }
    Quad { node_cell, keys, nk, mst, door_bit }
}

/// Parsed map for the multi-robot variant: same cell tables as Part One plus
/// connected-component bookkeeping. Components must be sealed — every one of
/// them holds exactly one entrance — so each robot is confined to its own.
struct MultiMap {
    cls: Vec<u32>,
    nbrs: Vec<Vec<u32>>,
    goal: u32,
    quads: Vec<Quad>,
}

fn parse_multi(text: &str) -> MultiMap {
    let rows: Vec<Vec<char>> = text.lines().map(|l| l.chars().collect()).collect();
    let h = rows.len();
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut grid_idx = vec![u32::MAX; h * w];
    let mut cls: Vec<u32> = Vec::new();
    let mut goal = 0u32;
    for (y, row) in rows.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '#' {
                continue;
            }
            let id = cls.len() as u32;
            grid_idx[y * w + x] = id;
            let code = match c {
                '@' => 0,
                'a'..='z' => {
                    let k = (c as u8 - b'a') as u32;
                    goal |= 1 << k;
                    (k << 2) | KEY
                }
                'A'..='Z' => ((c as u8 - b'A') as u32) << 2 | DOOR,
                _ => 0,
            };
            cls.push(code);
        }
    }
    let n = cls.len();
    let mut nbrs = vec![Vec::new(); n];
    for (y, row) in rows.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '#' {
                continue;
            }
            let id = grid_idx[y * w + x] as usize;
            for &(dx, dy) in &[(1isize, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                    continue;
                }
                let j = grid_idx[ny as usize * w + nx as usize];
                if j != u32::MAX {
                    nbrs[id].push(j);
                }
            }
        }
    }
    // Flood-fill components over non-wall cells in scan order.
    let mut comp_of = vec![u32::MAX; n];
    let mut comp_cells: Vec<Vec<u32>> = Vec::new();
    let mut stack: Vec<u32> = Vec::new();
    for seed in 0..n as u32 {
        if comp_of[seed as usize] != u32::MAX {
            continue;
        }
        let cid = comp_cells.len() as u32;
        comp_cells.push(Vec::new());
        comp_of[seed as usize] = cid;
        stack.push(seed);
        while let Some(c) = stack.pop() {
            comp_cells[cid as usize].push(c);
            for &j in &nbrs[c as usize] {
                if comp_of[j as usize] == u32::MAX {
                    comp_of[j as usize] = cid;
                    stack.push(j);
                }
            }
        }
    }
    // Entrances: re-scan the grid for '@' (class code 0 cannot distinguish
    // '@' from a plain passage).
    let mut entrance_of = vec![u32::MAX; comp_cells.len()];
    for (y, row) in rows.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '@' {
                let cell = grid_idx[y * w + x];
                let cid = comp_of[cell as usize] as usize;
                assert_eq!(entrance_of[cid], u32::MAX, "component {cid} holds two entrances");
                entrance_of[cid] = cell;
            }
        }
    }
    assert!(
        entrance_of.iter().all(|&e| e != u32::MAX),
        "every quadrant needs exactly one entrance"
    );
    let quads = (0..comp_cells.len())
        .map(|cid| build_quad(&cls, &nbrs, &comp_cells[cid], entrance_of[cid]))
        .collect();
    MultiMap { cls, nbrs, goal, quads }
}

/// A* over (keys-held mask, last-key node per robot). Because the quadrants
/// are sealed, each robot can only ever collect its own quadrant's keys, so
/// the heuristic sums per-quadrant MST lower bounds and stays consistent:
/// f never decreases along transitions, and the first popped goal state is
/// optimal. Transitions enumerate collection events — "robot r walks from
/// its current node straight to one still-uncollected key of its own
/// quadrant" — where the leg BFS treats closed doors and other uncollected
/// keys as walls (stepping on one would fire that key's event earlier).
struct RobotSearch {
    mm: MultiMap,
    stamp: Vec<u32>,
    gen: u32,
    legcache: HashMap<u64, u32>,
}

impl RobotSearch {
    fn new(mm: MultiMap) -> Self {
        let n = mm.cls.len();
        RobotSearch { stamp: vec![0; n], gen: 0, legcache: HashMap::new(), mm }
    }

    fn heur(&self, mask: u32, pos: &[u8; 4]) -> u32 {
        let mut h = 0u32;
        for r in 0..4 {
            let q = &self.mm.quads[r];
            let mut s = 0u32;
            for j in 0..q.nk {
                if mask & (1 << q.keys[j]) == 0 {
                    s |= 1 << j;
                }
            }
            h += q.mst[pos[r] as usize * (1 << q.nk) + s as usize];
        }
        h
    }

    /// Shortest walk inside quadrant r from a node to the given still-locked
    /// key, with closed doors and other uncollected keys blocking. Memoized
    /// on the only facts the BFS reads: quadrant, start node, target letter,
    /// and the quadrant-local projections of the global key mask.
    fn leg_dist(&mut self, r: usize, from_node: u32, target_letter: u32, mask: u32) -> Option<u32> {
        let (drel, krel, nk) = {
            let q = &self.mm.quads[r];
            let mut drel = 0u32;
            for l in 0..26u32 {
                let b = q.door_bit[l as usize];
                if b != 255 && mask & (1 << l) != 0 {
                    drel |= 1 << b;
                }
            }
            let mut krel = 0u32;
            for j in 0..q.nk {
                if mask & (1 << q.keys[j]) != 0 {
                    krel |= 1 << j;
                }
            }
            (drel, krel, q.nk)
        };
        let ck = (r as u64)
            | ((from_node as u64) << 2)
            | ((target_letter as u64) << 6)
            | ((drel as u64) << 11)
            | ((krel as u64) << 22);
        if let Some(&v) = self.legcache.get(&ck) {
            return if v == u32::MAX { None } else { Some(v) };
        }
        let j = self.mm.quads[r].keys.iter().position(|&l| l == target_letter).expect("target key lives in this quadrant");
        let start = self.mm.quads[r].node_cell[from_node as usize];
        let target = self.mm.quads[r].node_cell[j + 1];
        debug_assert!(nk <= 12);
        self.gen += 1;
        let gen = self.gen;
        let mut frontier = vec![start];
        self.stamp[start as usize] = gen;
        let mut d = 0u32;
        let mut result = None;
        while !frontier.is_empty() {
            let mut next = Vec::new();
            let mut hit = false;
            for &c in &frontier {
                for &nx in &self.mm.nbrs[c as usize] {
                    if self.stamp[nx as usize] == gen {
                        continue;
                    }
                    let code = self.mm.cls[nx as usize];
                    let letter = code >> 2;
                    let passable = match code & 3 {
                        KEY => mask & (1 << letter) != 0 || letter == target_letter,
                        DOOR => mask & (1 << letter) != 0,
                        _ => true,
                    };
                    if !passable {
                        continue;
                    }
                    self.stamp[nx as usize] = gen;
                    if nx == target {
                        hit = true;
                    }
                    next.push(nx);
                }
            }
            if hit {
                result = Some(d + 1);
                break;
            }
            frontier = next;
            d += 1;
        }
        self.legcache.insert(ck, result.unwrap_or(u32::MAX));
        result
    }

    fn solve(&mut self) -> Option<u32> {
        assert_eq!(self.mm.quads.len(), 4, "Part Two expects exactly four quadrants");
        let goal = self.mm.goal;
        let mask_bits = (1u64 << 26) - 1;
        let pack = |mask: u32, pos: &[u8; 4]| -> u64 {
            (mask as u64 & mask_bits)
                | (pos[0] as u64) << 26
                | (pos[1] as u64) << 30
                | (pos[2] as u64) << 34
                | (pos[3] as u64) << 38
        };
        let start_state = pack(0, &[0; 4]);
        let mut best: HashMap<u64, u32> = HashMap::new();
        best.insert(start_state, 0);
        let h0 = self.heur(0, &[0; 4]);
        // Heap orders by (f asc, g desc, insertion seq asc); Reverse turns
        // BinaryHeap's max-pop into that min-order. g is stored inverted.
        let mut heap: BinaryHeap<Reverse<(u32, u32, u64, u64)>> = BinaryHeap::new();
        heap.push(Reverse((h0, u32::MAX, 0u64, start_state)));
        let mut seq = 1u64;
        let mut expanded = 0u64;
        while let Some(Reverse((_, mg, _, state))) = heap.pop() {
            let g = u32::MAX - mg;
            if best.get(&state).copied() != Some(g) {
                continue; // stale entry superseded by a cheaper route
            }
            expanded += 1;
            let mask = (state & mask_bits) as u32;
            if mask == goal {
                eprintln!("expanded {expanded} states; leg cache {}", self.legcache.len());
                return Some(g);
            }
            let pos = [
                ((state >> 26) & 0xf) as u8,
                ((state >> 30) & 0xf) as u8,
                ((state >> 34) & 0xf) as u8,
                ((state >> 38) & 0xf) as u8,
            ];
            for r in 0..4 {
                let nk = self.mm.quads[r].nk;
                for j in 0..nk {
                    let letter = self.mm.quads[r].keys[j];
                    if mask & (1 << letter) != 0 {
                        continue;
                    }
                    let Some(leg) = self.leg_dist(r, pos[r] as u32, letter, mask) else {
                        continue;
                    };
                    let ng = g + leg;
                    let nmask = mask | (1 << letter);
                    let mut npos = pos;
                    npos[r] = (j + 1) as u8;
                    let ns = pack(nmask, &npos);
                    if best.get(&ns).copied().map_or(true, |b| ng < b) {
                        best.insert(ns, ng);
                        let h = self.heur(nmask, &npos);
                        heap.push(Reverse((ng + h, u32::MAX - ng, seq, ns)));
                        seq += 1;
                    }
                }
            }
        }
        eprintln!("search exhausted without collecting every key");
        None
    }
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
    let text = load_input();
    let map = parse(&text);
    match shortest_all_keys(&map) {
        Some(steps) => println!("Part A (steps to collect all keys): {steps}"),
        None => println!("Part A: no route collects every key"),
    }
    let mm = parse_multi(&split_quadrants(&text));
    let mut search = RobotSearch::new(mm);
    match search.solve() {
        Some(steps) => println!("Part B (four robots): {steps}"),
        None => println!("Part B: no route collects every key"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_one_single_door() {
        // Statement's first map: 8 steps (key a, then key b).
        let map = parse("#########\n#b.A.@.a#\n#########");
        assert_eq!(shortest_all_keys(&map), Some(8));
    }

    #[test]
    fn example_two_side_chamber() {
        // Statement's larger example: 86 steps.
        let map = parse(
            "########################\n\
             #f.D.E.e.C.b.A.@.a.B.c.#\n\
             ######################.#\n\
             #d.....................#\n\
             ########################",
        );
        assert_eq!(shortest_all_keys(&map), Some(86));
    }

    #[test]
    fn example_three_long_corridors() {
        // Statement example: 132 steps (b, a, c, d, f, e, g).
        let map = parse(
            "########################\n\
             #...............b.C.D.f#\n\
             #.######################\n\
             #.....@.a.B.c.d.A.e.F.g#\n\
             ########################",
        );
        assert_eq!(shortest_all_keys(&map), Some(132));
    }

    #[test]
    fn example_four_cross_layout() {
        // Statement example: 136 steps.
        let map = parse(
            "#################\n\
             #i.G..c...e..H.p#\n\
             ########.########\n\
             #j.A..b...f..D.o#\n\
             ########@########\n\
             #k.E..a...g..B.n#\n\
             ########.########\n\
             #l.F..d...h..C.m#\n\
             #################",
        );
        assert_eq!(shortest_all_keys(&map), Some(136));
    }

    #[test]
    fn example_five_pocket_map() {
        // Statement example: 81 steps.
        let map = parse(
            "########################\n\
             #@..............ac.GI.b#\n\
             ###d#e#f################\n\
             ###A#B#C################\n\
             ###g#h#i################\n\
             ########################",
        );
        assert_eq!(shortest_all_keys(&map), Some(81));
    }

    #[test]
    fn no_keys_on_map_is_zero_steps() {
        let map = parse("#####\n#.@.#\n#####");
        assert_eq!(shortest_all_keys(&map), Some(0));
    }

    #[test]
    fn unreachable_key_yields_none() {
        // Key walled off from the entrance forever.
        let map = parse("#######\n#@#.x#\n#######");
        assert_eq!(shortest_all_keys(&map), None);
    }

    fn part_two_solve(map: &str) -> Option<u32> {
        let mm = parse_multi(&split_quadrants(map));
        let mut search = RobotSearch::new(mm);
        search.solve()
    }

    #[test]
    fn split_transform_seals_the_cross() {
        let out = split_quadrants("#######\n#.....#\n#..@..#\n#.....#\n#######");
        assert_eq!(out, "#######\n#.@#@.#\n#.###.#\n#.@#@.#\n#######\n");
    }

    #[test]
    fn part_two_example_one_simple() {
        // Statement: 8 steps.
        let map = "#######\n#a.#Cd#\n##@#@##\n#######\n##@#@##\n#cB#Ab#\n#######";
        assert_eq!(part_two_solve(map), Some(8));
    }

    #[test]
    fn part_two_example_two_delayed_d() {
        // Statement: 24 steps (a, b, c first, then d through three doors).
        let map = "###############\n#d.ABC.#.....a#\n######@#@######\n###############\n######@#@######\n#b.....#.....c#\n###############";
        assert_eq!(part_two_solve(map), Some(24));
    }

    #[test]
    fn part_two_example_three_mixed() {
        // Statement: 32 steps.
        let map = "#############\n#DcBa.#.GhKl#\n#.###@#@#I###\n#e#d#####j#k#\n###C#@#@###J#\n#fEbA.#.FgHi#\n#############";
        assert_eq!(part_two_solve(map), Some(32));
    }

    #[test]
    fn part_two_example_four_choice() {
        // Statement: 72 steps (several routes collect keys in different orders).
        let map = "#############\n#g#f.D#..h#l#\n#F###e#E###.#\n#dCba@#@BcIJ#\n#############\n#nK.L@#@G...#\n#M###N#H###.#\n#o#m..#i#jk.#\n#############";
        assert_eq!(part_two_solve(map), Some(72));
    }
}