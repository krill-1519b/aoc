use std::env;
use std::fs;
use std::path::PathBuf;

// --- Day 9: Peaceful Parlor ----------------------------------------------
//
// The soft-serve machine's damaged side of the mainboard: a grid of tiles.
// '#' obstructions block traces; '.' damaged tiles have lost their shape;
// '|', '-', 'F', '7', 'L', 'J' are intact corner/straight traces. Every
// trace connects in EXACTLY TWO directions, so a damaged tile becomes
// forced once either (a) two known neighbour traces already point back at
// it (their wires need a destination) or (b) only two physical directions
// remain open (edges / obstructions close off the rest). Deduce to a fix
// point, then price every known trace (base time by shape, multiplied by
// the tile's position factor 1 + row + 1000*col).

/// Direction bits for the four neighbours.
const N: u8 = 1;
const S: u8 = 2;
const E: u8 = 4;
const W: u8 = 8;

/// Connection masks of the six trace shapes (statement order: | - F 7 L J).
const VERTICAL: u8 = N | S; // |
const HORIZONTAL: u8 = W | E; // -
const CORNER_F: u8 = S | E; // F
const CORNER_7: u8 = S | W; // 7
const CORNER_L: u8 = N | E; // L
const CORNER_J: u8 = N | W; // J

/// Base print times per shape in microseconds.
fn base_cost(mask: u8) -> Option<u64> {
    match mask {
        VERTICAL => Some(2),
        HORIZONTAL => Some(3),
        CORNER_F => Some(5),
        CORNER_7 => Some(7),
        CORNER_L => Some(11),
        CORNER_J => Some(13),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    /// '#': nothing may connect here.
    Blocked,
    /// '.': damaged, shape not yet deduced.
    Unknown,
    /// An intact or deduced trace with exactly two connection directions.
    Trace(u8),
}

#[derive(Debug)]
struct Board {
    rows: Vec<Vec<Cell>>,
    height: usize,
    width: usize,
}

fn parse_cell(ch: char) -> Option<Cell> {
    match ch {
        '#' => Some(Cell::Blocked),
        '.' => Some(Cell::Unknown),
        '|' => Some(Cell::Trace(VERTICAL)),
        '-' => Some(Cell::Trace(HORIZONTAL)),
        'F' => Some(Cell::Trace(CORNER_F)),
        '7' => Some(Cell::Trace(CORNER_7)),
        'L' => Some(Cell::Trace(CORNER_L)),
        'J' => Some(Cell::Trace(CORNER_J)),
        _ => None,
    }
}

/// Parse the sketch: rectangular, at least 1x1, only the eight statement
/// characters, framing whitespace per line tolerated, no interior blanks.
fn parse_board(input: &str) -> Result<Board, String> {
    if input.trim().is_empty() {
        return Err("empty input".into());
    }
    let mut rows: Vec<Vec<Cell>> = Vec::new();
    let mut width: Option<usize> = None;
    for (i, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            return Err(format!("blank line at row {}", i));
        }
        let chars: Vec<char> = line.chars().collect();
        for (j, ch) in chars.iter().enumerate() {
            if ch.is_whitespace() {
                return Err(format!(
                    "interior whitespace at row {} col {}",
                    i, j
                ));
            }
            parse_cell(*ch)
                .ok_or_else(|| format!("unexpected tile {:?} at row {} col {}", ch, i, j))?;
        }
        match width {
            None => width = Some(chars.len()),
            Some(w) if chars.len() != w => {
                return Err(format!(
                    "ragged grid: row {} has {} cols, expected {}",
                    i,
                    chars.len(),
                    w
                ))
            }
            _ => {}
        }
        rows.push(chars.iter().map(|&c| parse_cell(c).unwrap()).collect());
    }
    Ok(Board {
        height: rows.len(),
        width: width.unwrap(),
        rows,
    })
}

/// Direction indices [N, E, S, W] as (dx, dy) with bit masks.
const STEPS: [(isize, isize, u8); 4] = [
    (0, -1, N),
    (1, 0, E),
    (0, 1, S),
    (-1, 0, W),
];

/// Opposite direction bit (the way a neighbour must face BACK at us).
fn opp(bit: u8) -> u8 {
    match bit {
        N => S,
        S => N,
        E => W,
        W => E,
        _ => unreachable!("single-bit direction"),
    }
}

/// Deduce to a fix point. Returns the resulting board, the total print time
/// (u64) over every known trace, and how many damaged tiles got a shape.
fn deduce(board: &mut Board) -> Result<(Vec<String>, u64, usize), String> {
    let (h, w) = (board.height, board.width);
    let mut deduced = 0usize;
    let mut changed;
    loop {
        changed = false;
        for y in 0..h {
            for x in 0..w {
                if !matches!(board.rows[y][x], Cell::Unknown) {
                    continue;
                }
                // K: known neighbour traces facing back (mandatory partners);
                // U: undeduced neighbours (possible partners).
                let mut k: u8 = 0;
                let mut u: u8 = 0;
                for &(dx, dy, bit) in &STEPS {
                    let (nx, ny) = (x as isize + dx, y as isize + dy);
                    if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                        continue;
                    }
                    match board.rows[ny as usize][nx as usize] {
                        Cell::Unknown => u |= bit,
                        // The neighbour must face BACK at us: its mask must
                        // contain the opposite direction of our step.
                        Cell::Trace(m) if m & opp(bit) != 0 => k |= bit,
                        _ => {}
                    }
                }
                if k.count_ones() > 2 {
                    return Err(format!(
                        "conflict: damaged tile at ({},{}) faces more than two known traces",
                        x, y
                    ));
                }
                let pick = if k.count_ones() == 2 {
                    Some(k)
                } else {
                    let c = k | u;
                    if c.count_ones() == 2 {
                        Some(c)
                    } else {
                        None
                    }
                };
                if let Some(m) = pick {
                    board.rows[y][x] = Cell::Trace(m);
                    deduced += 1;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut total = 0u64;
    let mut out: Vec<String> = Vec::with_capacity(h);
    for (y, row) in board.rows.iter().enumerate() {
        let mut line = String::with_capacity(w);
        for (x, cell) in row.iter().enumerate() {
            let ch = match cell {
                Cell::Blocked => '#',
                Cell::Unknown => '.',
                Cell::Trace(m) => {
                    let base = base_cost(*m).unwrap();
                    total += base * (1 + y as u64 + 1000 * x as u64);
                    match *m {
                        VERTICAL => '|',
                        HORIZONTAL => '-',
                        CORNER_F => 'F',
                        CORNER_7 => '7',
                        CORNER_L => 'L',
                        CORNER_J => 'J',
                        _ => unreachable!(),
                    }
                }
            };
            line.push(ch);
        }
        out.push(line);
    }
    Ok((out, total, deduced))
}

/// Part One over the raw puzzle text. Returns the resulting board (as
/// printable rows), the total print time, and the number of damaged tiles
/// that got a shape.
fn print_estimate(input: &str) -> Result<(Vec<String>, u64, usize), String> {
    let mut board = parse_board(input)?;
    deduce(&mut board)
}

// --- Part Two ------------------------------------------------------------
//
// Repair EVERY damaged tile so that all traces form one giant closed loop:
// every arm lands on a non-obstruction tile inside the board, joins mutually
// with its neighbour's arm, and the traced tiles connect into a single
// circuit. Modeled as an edge-selection problem over grid adjacency edges —
// each trace is exactly two incident ON edges. Fixed traces pin their edges
// immediately; unit propagation closes vertices with a unique completion;
// MRV backtracking (fewest-completions vertex first) resolves the rest,
// pruned by premature-ring detection and connectedness of still-possible
// edges.

const NODE_LIMIT: u64 = 2_000_000;

/// Path-halving disjoint-set union.
struct Dsu {
    par: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Dsu {
            par: (0..n).collect(),
        }
    }
    fn find(&mut self, mut a: usize) -> usize {
        while self.par[a] != a {
            self.par[a] = self.par[self.par[a]];
            a = self.par[a];
        }
        a
    }
    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.par[rb] = ra;
        }
    }
}

struct P2 {
    h: usize,
    w: usize,
    /// 0 '#', 1 fixed trace, 2 dot
    kind: Vec<u8>,
    /// connection mask of fixed traces
    arm_mask: Vec<u8>,
    dots: Vec<usize>,
    n_traced: usize,
    nh: usize, // horizontal edges: y*(w-1)+x
    inc: Vec<Vec<(u8, usize, u8)>>, // per vertex: (edge type h/v, id, own direction bit)
    val: Vec<i8>, // -1 ?, 0 off, 1 on ; v-edges offset by nh
    dec: Vec<u8>, // decided incident edges
    on: Vec<u8>, // decided-ON incident edges
    nodes: u64,
}

fn p2_gid(t: u8, id: usize, nh: usize) -> usize {
    if t == 0 {
        id
    } else {
        nh + id
    }
}

impl P2 {
    fn new(board: &Board) -> Self {
        let (h, w) = (board.height, board.width);
        let v = h * w;
        let vi = |y: usize, x: usize| y * w + x;
        let mut kind = vec![0u8; v];
        let mut arm_mask = vec![0u8; v];
        let mut dots = Vec::new();
        let mut n_traced = 0usize;
        for y in 0..h {
            for x in 0..w {
                match board.rows[y][x] {
                    Cell::Blocked => {}
                    Cell::Unknown => {
                        kind[vi(y, x)] = 2;
                        dots.push(vi(y, x));
                        n_traced += 1;
                    }
                    Cell::Trace(m) => {
                        kind[vi(y, x)] = 1;
                        arm_mask[vi(y, x)] = m;
                        n_traced += 1;
                    }
                }
            }
        }
        let nh = h * (w.saturating_sub(1));
        let mut inc = vec![Vec::new(); v];
        for y in 0..h {
            for x in 0..w {
                let i = vi(y, x);
                if x > 0 {
                    inc[i].push((0, he_id(y, x - 1, w), W));
                }
                if x + 1 < w {
                    inc[i].push((0, he_id(y, x, w), E));
                }
                if y > 0 {
                    inc[i].push((1, ve_id(y - 1, x, w), N));
                }
                if y + 1 < h {
                    inc[i].push((1, ve_id(y, x, w), S));
                }
            }
        }
        P2 {
            h,
            w,
            kind,
            arm_mask,
            dots,
            n_traced,
            nh,
            inc,
            val: vec![-1i8; nh + (h.saturating_sub(1)) * w],
            dec: vec![0u8; v],
            on: vec![0u8; v],
            nodes: 0,
        }
    }

    fn e_ends(&self, g: usize) -> (usize, usize) {
        let (y, x) = if g < self.nh {
            (g / (self.w - 1), g % (self.w - 1))
        } else {
            let q = g - self.nh;
            (q / self.w, q % self.w)
        };
        if g < self.nh {
            (y * self.w + x, y * self.w + x + 1)
        } else {
            (y * self.w + x, (y + 1) * self.w + x)
        }
    }

    /// Sets an edge value; false on conflict with an already-set value.
    fn set_val(&mut self, g: usize, b: i8) -> bool {
        if self.val[g] != -1 {
            return self.val[g] == b;
        }
        self.val[g] = b;
        let (a, bb) = self.e_ends(g);
        self.dec[a] += 1;
        self.dec[bb] += 1;
        if b == 1 {
            self.on[a] += 1;
            self.on[bb] += 1;
        }
        true
    }

    fn snap(&self) -> (Vec<i8>, Vec<u8>, Vec<u8>) {
        (self.val.clone(), self.dec.clone(), self.on.clone())
    }

    fn restore(&mut self, s: (Vec<i8>, Vec<u8>, Vec<u8>)) {
        self.val = s.0;
        self.dec = s.1;
        self.on = s.2;
    }

    /// LIFO worklist unit propagation: any vertex whose pending incident
    /// edges admit exactly one way to reach degree two (need 0 or need all)
    /// has those edges forced.
    fn propagate(&mut self, seed_all: bool) -> bool {
        let v = self.h * self.w;
        let mut queue: Vec<usize> = Vec::new();
        if seed_all {
            for i in 0..v {
                if self.kind[i] != 0 && (self.dec[i] as usize) < self.inc[i].len() {
                    queue.push(i);
                }
            }
        }
        while let Some(iv) = queue.pop() {
            if self.kind[iv] == 0 || self.dec[iv] as usize >= self.inc[iv].len() {
                continue;
            }
            let need = 2usize.wrapping_sub(self.on[iv] as usize);
            let mut pend: Vec<(usize, i8)> = Vec::new(); // (edge, none yet)
            for &(t, id, _bit) in &self.inc[iv] {
                let g = p2_gid(t, id, self.nh);
                if self.val[g] == -1 {
                    pend.push((g, 0));
                }
            }
            let u = pend.len();
            if need > u {
                return false;
            }
            if u == 0 {
                // incomplete vertex with no pending edges left to assign
                return false;
            }
            if need == 0 || need == u {
                let b = if need == u { 1 } else { 0 };
                for (g, _b) in pend {
                    let (a, bb) = self.e_ends(g);
                    if !self.set_val(g, b) {
                        return false;
                    }
                    queue.push(a);
                    queue.push(bb);
                }
            }
        }
        true
    }

    /// Permanent-ON subgraph rules: (R1) a vertex with more than two ON
    /// arms is dead; (R2) a component fully at degree two is a closed ring —
    /// illegal while other traced vertices still lie outside it.
    fn cycle_check(&self) -> Result<(), String> {
        let v = self.h * self.w;
        let ne = self.val.len();
        let mut deg = vec![0u8; v];
        for g in 0..ne {
            if self.val[g] != 1 {
                continue;
            }
            let (a, b) = self.e_ends(g);
            deg[a] += 1;
            deg[b] += 1;
        }
        for iv in 0..v {
            if self.kind[iv] != 0 && deg[iv] > 2 {
                return Err(format!(
                    "vertex has {} arms at ({},{}): not a valid repair",
                    deg[iv],
                    iv % self.w,
                    iv / self.w
                ));
            }
        }
        let mut vis = vec![false; v];
        for s in 0..v {
            if self.kind[s] == 0 || vis[s] || deg[s] == 0 {
                continue;
            }
            let mut comp = vec![s];
            vis[s] = true;
            let mut all_deg2 = true;
            let mut ci = 0usize;
            while ci < comp.len() {
                let cv = comp[ci];
                ci += 1;
                if deg[cv] != 2 {
                    all_deg2 = false;
                }
                for &(t, id, _bit) in &self.inc[cv] {
                    let g = p2_gid(t, id, self.nh);
                    if self.val[g] != 1 {
                        continue;
                    }
                    let (a, b) = self.e_ends(g);
                    let to = if a == cv { b } else { a };
                    if !vis[to] {
                        vis[to] = true;
                        comp.push(to);
                    }
                }
            }
            if all_deg2 && comp.len() < self.n_traced {
                return Err(format!("premature ring of {} tiles", comp.len()));
            }
        }
        Ok(())
    }

    /// Every traced vertex must stay reachable through edges that are not
    /// ruled out (value != 0).
    fn connect_prune(&self) -> Result<(), String> {
        let v = self.h * self.w;
        let mut dsu = Dsu::new(v);
        for g in 0..self.val.len() {
            if self.val[g] == 0 {
                continue;
            }
            let (a, b) = self.e_ends(g);
            dsu.union(a, b);
        }
        let mut root = None;
        for iv in 0..v {
            if self.kind[iv] == 0 {
                continue;
            }
            let f = dsu.find(iv);
            match root {
                None => root = Some(f),
                Some(r) if r != f => return Err("disconnected".into()),
                _ => {}
            }
        }
        Ok(())
    }

    fn finalize(&self) -> Result<(Vec<String>, u64), String> {
        let v = self.h * self.w;
        for iv in 0..v {
            if self.kind[iv] == 0 {
                continue;
            }
            if self.dec[iv] as usize != self.inc[iv].len() || self.on[iv] != 2 {
                return Err("incomplete board".into());
            }
        }
        let mut total = 0u64;
        let mut board = Vec::with_capacity(self.h);
        let mut mask_of = vec![0u8; v];
        for iv in 0..v {
            if self.kind[iv] == 0 {
                continue;
            }
            let mut m = 0u8;
            for &(t, id, bit) in &self.inc[iv] {
                if self.val[p2_gid(t, id, self.nh)] == 1 {
                    m |= bit;
                }
            }
            mask_of[iv] = m;
        }
        for y in 0..self.h {
            let mut line = String::with_capacity(self.w);
            for x in 0..self.w {
                let iv = y * self.w + x;
                if self.kind[iv] == 0 {
                    line.push('#');
                    continue;
                }
                let base = base_cost(mask_of[iv]).ok_or_else(|| {
                    format!("impossible degree pattern at ({},{})", x, y)
                })?;
                let ch = match mask_of[iv] {
                    VERTICAL => '|',
                    HORIZONTAL => '-',
                    CORNER_F => 'F',
                    CORNER_7 => '7',
                    CORNER_L => 'L',
                    CORNER_J => 'J',
                    _ => unreachable!(),
                };
                line.push(ch);
                total += base * (1 + y as u64 + 1000 * x as u64);
            }
            board.push(line);
        }
        // single-component check over ON edges
        let mut dsu = Dsu::new(v);
        for g in 0..self.val.len() {
            if self.val[g] == 1 {
                let (a, b) = self.e_ends(g);
                dsu.union(a, b);
            }
        }
        let mut root = None;
        for iv in 0..v {
            if self.kind[iv] == 0 {
                continue;
            }
            let f = dsu.find(iv);
            match root {
                None => root = Some(f),
                Some(r) if r != f => return Err("multiple circuits".into()),
                _ => {}
            }
        }
        Ok((board, total))
    }

    fn combo(on_picks: &mut Vec<Vec<usize>>, pend: &[usize], k: usize, start: usize, cur: &mut Vec<usize>) {
        if k == 0 {
            on_picks.push(cur.clone());
            return;
        }
        for i in start..=pend.len() - k {
            cur.push(pend[i]);
            Self::combo(on_picks, pend, k - 1, i + 1, cur);
            cur.pop();
        }
    }

    fn search(&mut self, deep: bool) -> Result<(Vec<String>, u64), String> {
        loop {
            self.nodes += 1;
            if self.nodes > NODE_LIMIT {
                return Err("node limit exceeded".into());
            }
            if !self.propagate(false) {
                return Err("contradiction".into());
            }
            if deep || self.nodes % 8 == 0 {
                self.connect_prune()?;
            }
            self.cycle_check()?;

            let mut best: Option<usize> = None;
            let mut best_n = usize::MAX;
            let mut best_opts: Vec<Vec<usize>> = Vec::new(); // picks are indices into pending list
            let mut unit_fix: Vec<(usize, Vec<usize>, usize)> = Vec::new(); // (vertex, pending edges, need)

            for &dv in &self.dots {
                if self.dec[dv] as usize >= self.inc[dv].len() {
                    continue;
                }
                let need = 2usize.wrapping_sub(self.on[dv] as usize);
                let mut pend: Vec<usize> = Vec::new();
                for &(t, id, _bit) in &self.inc[dv] {
                    let g = p2_gid(t, id, self.nh);
                    if self.val[g] == -1 {
                        pend.push(g);
                    }
                }
                let u = pend.len();
                if need > u {
                    return Err("over-subscribed vertex".into());
                }
                let pick = need.min(u - need);
                let mut c = 1usize;
                for i in 0..pick {
                    c = c * (u - i) / (i + 1);
                }
                if c == 1 {
                    unit_fix.push((dv, pend, need));
                    continue;
                }
                if c < best_n {
                    best_n = c;
                    best = Some(dv);
                    best_opts.clear();
                    Self::combo(&mut best_opts, &pend, need, 0, &mut Vec::new());
                }
            }
            if !unit_fix.is_empty() {
                for (_dv, pend, need) in unit_fix {
                    let b = if need == 0 { 0 } else { 1 };
                    for g in pend {
                        if self.val[g] != -1 {
                            if self.val[g] != b {
                                return Err("unit-fix clash".into());
                            }
                        } else {
                            self.set_val(g, b);
                        }
                    }
                }
                continue;
            }
            let bv = match best {
                None => return self.finalize(),
                Some(bv) => bv,
            };
            for pick_edges in &best_opts {
                let snap = self.snap();
                let on_set: std::collections::HashSet<usize> =
                    pick_edges.iter().copied().collect();
                let bv_inc: Vec<(u8, usize, u8)> = self.inc[bv].clone();
                for (t, id, _bit) in bv_inc {
                    let g = p2_gid(t, id, self.nh);
                    if self.val[g] == -1 {
                        self.set_val(g, if on_set.contains(&g) { 1 } else { 0 });
                    }
                }
                match self.search(true) {
                    Ok(r) => return Ok(r),
                    Err(_e) => self.restore(snap),
                }
            }
            return Err("dead end".into());
        }
    }

    fn solve(initial: &Board) -> Result<(Vec<String>, u64), String> {
        let mut p = P2::new(initial);
        // dead edges touching obstructions
        for g in 0..p.val.len() {
            let (a, b) = p.e_ends(g);
            if p.kind[a] == 0 || p.kind[b] == 0 {
                p.set_val(g, 0);
            }
        }
        // pin fixed traces
        for iv in 0..p.h * p.w {
            if p.kind[iv] != 1 {
                continue;
            }
            let items: Vec<(u8, usize, u8)> = p.inc[iv].clone();
            for (t, id, bit) in items {
                let g = p2_gid(t, id, p.nh);
                let want: i8 = if p.arm_mask[iv] & bit != 0 { 1 } else { 0 };
                if !p.set_val(g, want) {
                    return Err("fixed-trace edge clash".into());
                }
            }
        }
        // feasibility sweep
        for iv in 0..p.h * p.w {
            if p.kind[iv] == 0 {
                continue;
            }
            let u = p.inc[iv].len() as u32 - p.dec[iv] as u32;
            if p.on[iv] > 2 || p.on[iv] as u32 + u < 2 {
                return Err("infeasible vertex".into());
            }
        }
        if !p.propagate(true) {
            return Err("initial contradiction".into());
        }
        p.search(true)
    }
}

fn he_id(y: usize, x: usize, w: usize) -> usize {
    y * (w - 1) + x
}
fn ve_id(y: usize, x: usize, w: usize) -> usize {
    y * w + x
}

/// Part Two over the raw puzzle text. Returns the repaired board and its
/// total print time.
fn solve_single_loop(input: &str) -> Result<(Vec<String>, u64), String> {
    let board = parse_board(input)?;
    P2::solve(&board)
}

fn load_input() -> Result<String, String> {
    for dir in [".", env!("CARGO_MANIFEST_DIR")] {
        let p = PathBuf::from(dir).join("input.txt");
        if p.exists() {
            return fs::read_to_string(&p).map_err(|e| e.to_string());
        }
    }
    Err("input.txt not found".into())
}

fn main() {
    let input = load_input().expect("cannot load input.txt");
    let (board, total, deduced) = print_estimate(&input).expect("invalid board part one");
    println!("Part A (print estimate) : {}", total);
    println!(
        "  ({} x {} board, {} damaged tiles deduced)",
        board.len(),
        board.first().map(|l| l.len()).unwrap_or(0),
        deduced
    );
    let (rep_board, rep_total) = solve_single_loop(&input).expect("unrepairable board part two");
    println!("Part B (full single-loop repair) : {}", rep_total);
    println!(
        "  (repaired {} x {} board, {} traced tiles)",
        rep_board.len(),
        rep_board.first().map(|l| l.len()).unwrap_or(0),
        rep_board
            .iter()
            .map(|l| l.chars().filter(|c| *c != '#').count())
            .sum::<usize>()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // All figures pinned verbatim from the live puzzle statement.
    const EX1_IN: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";
    const EX1_FINAL: &[&str] = &[
        "F-7#F7",
        "L.....",
        "F..JF.",
        "L..7..",
        "F.....",
        "L-J#LJ",
    ];
    const EX2_IN: &str = "\
F-7
|#|
L-J
";
    const EX3_IN: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
    const EX3_FINAL: &[&str] = &[
        "F7F-.....7",
        "|||F..|L..",
        "..||FJL-..",
        "...LJF-..J",
        "L..7#L..-7",
        "F..JF-.F7|",
        "|F7#L..|||",
        "|||F...JLJ",
        "||||..---7",
        "LJLJL----J",
    ];

    fn strs(rows: &[&str]) -> Vec<String> {
        rows.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn statement_example_one_full_deduction() {
        let (board, total, deduced) = print_estimate(EX1_IN).unwrap();
        assert_eq!(board, strs(EX1_FINAL), "deduced board");
        assert_eq!(total, 290_521, "total print time");
        // 17 traced tiles in the statement's final board (5+1+3+2+1+5) minus
        // the 4 intact traces given in the input leaves 13 damaged tiles
        // that were deduced along the way.
        let traced = board
            .iter()
            .map(|line| line.chars().filter(|c| !matches!(c, '#' | '.')).count())
            .sum::<usize>();
        assert_eq!(traced, 17);
        assert_eq!(deduced, 13);
    }

    #[test]
    fn statement_example_two_all_intact() {
        let (board, total, deduced) = print_estimate(EX2_IN).unwrap();
        assert_eq!(
            board,
            vec!["F-7".to_string(), "|#|".to_string(), "L-J".to_string()]
        );
        // Nothing is damaged, so the estimate prices every given trace:
        // F@f1, -@f1001, 7@f2001, |@f2, |@f2002, L@f3, -@f1003, J@f2003.
        assert_eq!(
            total,
            5 * 1 + 3 * 1001 + 7 * 2001 + 2 * 2 + 2 * 2002 + 11 * 3 + 3 * 1003 + 13 * 2003,
            "= 50104"
        );
        assert_eq!(total, 50_104);
        assert_eq!(deduced, 0);
    }

    #[test]
    fn statement_example_three_large() {
        let (board, total, _) = print_estimate(EX3_IN).unwrap();
        assert_eq!(board, strs(EX3_FINAL), "deduced board");
        assert_eq!(total, 1_853_455, "total print time");
    }

    #[test]
    fn position_factor_rule_from_statement() {
        // Statement: a J in the bottom-right corner of a 26-tall x 3-wide
        // board takes 13 * 2026 microseconds, 2026 = 1 + 25 + 2000.
        let mut g = vec![vec![Cell::Unknown; 3]; 26];
        for row in &mut g {
            row[0] = Cell::Blocked;
            row[2] = Cell::Blocked;
        }
        for r in 0..26 {
            g[r][1] = Cell::Trace(VERTICAL);
        }
        g[25][2] = Cell::Trace(CORNER_J);
        let mut b = Board { rows: g, height: 26, width: 3 };
        let (_, total, _) = deduce(&mut b).unwrap();
        let tail = 13 * 2_026;
        assert_eq!(tail, 26_338, "statement: J there costs 13 * 2026");
        let head: u64 = (0..26).map(|y| 2 * (1 + y as u64 + 1000)).sum();
        assert_eq!(total, head + tail);
    }

    #[test]
    fn bare_corner_grid_deduces_all_four_shapes() {
        // A 2x2 grid of damaged tiles: every corner has exactly two open
        // directions, so all four shapes follow with no given traces.
        let (board, total, deduced) = print_estimate("..\n..").unwrap();
        assert_eq!(board, strs(&["F7", "LJ"]));
        assert_eq!(deduced, 4);
        assert_eq!(
            total,
            5 * 1 + 7 * 1001 + 11 * 2 + 13 * 1002,
            "F@(0,0) 7@(1,0) L@(0,1) J@(1,1)"
        );
    }

    #[test]
    fn lone_column_forces_only_the_middle() {
        // Width-1 column of three dots: only the middle tile sees two open
        // directions; the endpoints each see one (no single-arm shape exists)
        // and stay undeduced.
        let (board, total, deduced) = print_estimate(".\n.\n.").unwrap();
        assert_eq!(board, strs(&[".", "|", "."]));
        assert_eq!(deduced, 1);
        assert_eq!(total, 2 * (1 + 1));
    }

    #[test]
    fn overconstrained_dot_is_a_conflict() {
        // Centre dot faced by four known traces pointing inward: no shape
        // can connect four wires, so the sketch is contradictory.
        let err = print_estimate("#|#\n-.-\n#|#").unwrap_err();
        assert!(err.contains("conflict"), "got: {err}");
    }

    #[test]
    fn parser_rejects_malformed_grids() {
        assert!(parse_board("").is_err());
        assert!(parse_board("   \n").is_err());
        assert!(parse_board("#\n#\n\n#").is_err(), "blank interior line");
        assert!(parse_board("# .").is_err(), "interior whitespace");
        assert!(parse_board("F G").is_err(), "space splits tiles");
        assert!(parse_board("F-G-X").is_err(), "unlisted character X");
        assert!(parse_board("f7l").is_err(), "wrong case");
        assert!(parse_board("##\n#").is_err(), "ragged grid");
        // Framing whitespace is tolerated.
        let b = parse_board("  F-7  \n |#| \n L-J ").unwrap();
        assert_eq!(b.height, 3);
        assert_eq!(b.width, 3);
    }

    #[test]
    fn real_input_anchors() {
        let input = load_input().expect("input.txt");
        let board = parse_board(&input).unwrap();
        assert_eq!((board.height, board.width), (140, 140));
        let lines: Vec<&str> = input.lines().collect();
        assert_eq!(
            lines[0],
            "#....#..#..#........#...7.......F...-.F....#..........F..-7.7.............-....F...-......##.........#....#....#..F.F.......7..............."
        );
        assert_eq!(
            lines[139],
            "...###..#...................J...#.......L.........#....#.....#.................L..#......#............J..........J......#...........-......."
        );
        let counts = |c: char| input.matches(c).count();
        assert_eq!(counts('#'), 542);
        assert_eq!(counts('.'), 13_172);
        assert_eq!(counts('|'), 1_267);
        assert_eq!(counts('-'), 1_073);
        assert_eq!(counts('F'), 911);
        assert_eq!(counts('7'), 919);
        assert_eq!(counts('L'), 851);
        assert_eq!(counts('J'), 865);
        let given = 19_600 - 542 - 13_172;
        assert_eq!(given, 5_886, "intact traces");
    }

    // ---- Part Two ---------------------------------------------------------

    const EX1_P2_IN: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";
    const EX1_P2_FINAL: &[&str] = &[
        "F-7#F7",
        "L7|FJ|",
        "FJLJFJ",
        "L7F7L7",
        "FJ|L7|",
        "L-J#LJ",
    ];
    const EX3_P2_FINAL: &[&str] = &[
        "F7F-7F7F-7",
        "|||FJ||L7|",
        "||||FJL-J|",
        "|LJLJF---J",
        "L--7#L---7",
        "F--JF-7F7|",
        "|F7#L7||||",
        "|||F7|LJLJ",
        "|||||L---7",
        "LJLJL----J",
    ];

    /// Independent re-check of a claimed single-loop repair: obstructions and
    /// intact traces preserved verbatim, every arm mutually joined inside the
    /// board, and one connected circuit; returns the recomputed print time.
    fn validate_repair(orig: &str, rep: &[String]) -> u64 {
        let h = orig.lines().count();
        let w = orig.lines().next().unwrap().len();
        assert_eq!(rep.len(), h);
        let mut total = 0u64;
        let mut traced = 0usize;
        for y in 0..h {
            let o = orig.lines().nth(y).unwrap();
            assert_eq!(rep[y].len(), w);
            for x in 0..w {
                let c = o.chars().nth(x).unwrap();
                let r = rep[y].chars().nth(x).unwrap();
                if c == '#' {
                    assert_eq!(r, '#', "obstruction moved at ({},{})", x, y);
                    continue;
                }
                if c != '.' {
                    assert_eq!(r, c, "intact trace changed at ({},{})", x, y);
                }
                let (mask, cost) = match r {
                    '|' => (VERTICAL, 2),
                    '-' => (HORIZONTAL, 3),
                    'F' => (CORNER_F, 5),
                    '7' => (CORNER_7, 7),
                    'L' => (CORNER_L, 11),
                    'J' => (CORNER_J, 13),
                    other => panic!("bad tile {:?} at ({},{})", other, x, y),
                };
                traced += 1;
                total += cost * (1 + y as u64 + 1000 * x as u64);
                for &(dx, dy, bit, opp_bit) in &[(0i32, -1, N, S), (1, 0, E, W), (0, 1, S, N), (-1, 0, W, E)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    let neighbor_back = nx >= 0
                        && ny >= 0
                        && nx < w as i32
                        && ny < h as i32
                        && !matches!(rep[ny as usize].chars().nth(nx as usize).unwrap(), '#' | '.')
                        && matches!(
                            parse_cell(rep[ny as usize].chars().nth(nx as usize).unwrap()),
                            Some(Cell::Trace(m)) if m & opp_bit != 0
                        );
                    assert_eq!(
                        (mask & bit) != 0,
                        neighbor_back,
                        "arm mismatch at ({},{}) dir {:?}",
                        x,
                        y,
                        bit
                    );
                }
            }
        }
        // single-component over traced tiles (BFS through mutual arms)
        let mut seen = vec![false; h * w];
        let mut root = None;
        for s in 0..h * w {
            if seen[s] || orig.lines().nth(s / w).unwrap().chars().nth(s % w).unwrap() == '#' {
                continue;
            }
            if root.is_none() {
                root = Some(s);
            }
            break;
        }
        let root = root.unwrap_or(0);
        let mut st = vec![root];
        seen[root] = true;
        while let Some(v) = st.pop() {
            let (y, x) = (v / w, v % w);
            for &(dx, dy, bit, _o) in &[(0i32, -1, N, S), (1, 0, E, W), (0, 1, S, N), (-1, 0, W, E)] {
                if rep[y].chars().nth(x).unwrap() == '#' {
                    continue;
                }
                let mask = match rep[y].chars().nth(x).unwrap() {
                    '|' => VERTICAL,
                    '-' => HORIZONTAL,
                    'F' => CORNER_F,
                    '7' => CORNER_7,
                    'L' => CORNER_L,
                    'J' => CORNER_J,
                    _ => unreachable!(),
                };
                if mask & bit == 0 {
                    continue;
                }
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                let tv = ny as usize * w + nx as usize;
                if !seen[tv] {
                    seen[tv] = true;
                    st.push(tv);
                }
            }
        }
        let unvisited = (0..h * w)
            .filter(|s| orig.lines().nth(*s / w).unwrap().chars().nth(*s % w).unwrap() != '#' && !seen[*s])
            .count();
        assert_eq!(unvisited, 0, "circuit is not connected");
        assert_eq!(traced, h * w - count_chars(orig, '#'));
        total
    }

    fn count_chars(s: &str, c: char) -> usize {
        s.matches(c).count()
    }

    #[test]
    fn statement_part_two_example_one() {
        let (board, total) = solve_single_loop(EX1_P2_IN).unwrap();
        assert_eq!(board, strs(EX1_P2_FINAL));
        assert_eq!(total, 662_985, "fully repaired small mainboard");
        let t2 = validate_repair(EX1_P2_IN, &board);
        assert_eq!(t2, total, "independent re-pricing");
    }

    #[test]
    fn statement_part_two_example_three() {
        let (board, total) = solve_single_loop(EX3_FINAL.join("\n").as_str()).unwrap();
        assert_eq!(board, strs(EX3_P2_FINAL));
        assert_eq!(total, 2_663_193, "fully repaired larger mainboard");
        let t2 = validate_repair(&EX3_FINAL.join("\n"), &board);
        assert_eq!(t2, total, "independent re-pricing");
    }

    #[test]
    fn repair_is_composable_with_part_one() {
        // Part One deductions are consequences the loop must satisfy too:
        // repairing the ORIGINAL sketch and its deduced form give the same
        // board (and thus the same price).
        let a = solve_single_loop(EX1_IN).unwrap();
        let b = solve_single_loop(EX1_P2_IN).unwrap();
        assert_eq!(a.0, b.0, "ex1 repair identical before/after deduction");
        assert_eq!(a.1, b.1);
    }

    #[test]
    fn unreparable_boards_are_rejected() {
        // A straight 1x3 strip cannot close into a loop at all.
        assert!(solve_single_loop("...\n").is_err());
        // Clashing fixed neighbours: F wants a partner below-left of J's
        // column position; J never faces down, so the shared edge is dead
        // while F demands it.
        assert!(solve_single_loop("FJ").is_err());
    }

    #[test]
    fn real_input_part_two_anchors() {
        let input = load_input().expect("input.txt");
        let (board, total) = solve_single_loop(&input).unwrap();
        // cross-checked against the independent Node reference (identical
        // repaired board letter-for-letter) and a standalone rule checker
        assert_eq!(total, 8_636_768_232);
        // every non-obstruction tile became a trace: 19600 - 542 = 19058
        let tiled: usize = board.iter().map(|l| l.chars().filter(|c| *c != '#').count()).sum();
        assert_eq!(tiled, 19_058);
        let t2 = validate_repair(&input, &board);
        assert_eq!(t2, total, "independent re-pricing");
    }
}