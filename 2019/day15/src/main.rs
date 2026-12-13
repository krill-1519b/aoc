use std::collections::{HashMap, VecDeque};
use std::fs;/// opcode 9 (relative base offset), and zero-filled memory that grows
/// on demand beyond the initial program. Same core as 2019 day 9, but
/// inputs arrive lazily via `feed` so an interactive driver can react
/// to each paint/turn pair without restarting the program.
struct Cpu {
    mem: Vec<i64>,
    ip: usize,
    rb: i64,
    inputs: VecDeque<i64>,
    out: Vec<i64>,
}

impl Cpu {
    fn new(prog_in: &str) -> Self {
        let mem: Vec<i64> = prog_in
            .trim()
            .split(',')
            .map(|s| s.trim().parse().expect("intcode value"))
            .collect();
        Cpu { mem, ip: 0, rb: 0, inputs: VecDeque::new(), out: Vec::new() }
    }

    fn mode(&self, instr: i64, k: usize) -> i64 {
        (instr / 10i64.pow(2 + k as u32)) % 10
    }

    /// Resolve a parameter's raw operand to a memory address per its mode;
    /// negative addresses are invalid per the statement.
    fn addr(&self, raw: i64, mode: i64) -> i64 {
        let a = match mode {
            2 => self.rb + raw,
            _ => raw,
        };
        assert!(a >= 0, "negative memory address {a} at ip {}", self.ip);
        a
    }

    fn read(&mut self, a: i64) -> i64 {
        let a = a as usize;
        if self.mem.len() <= a {
            self.mem.resize(a + 1, 0);
        }
        self.mem[a]
    }

    fn write(&mut self, a: i64, v: i64) {
        let a = a as usize;
        if self.mem.len() <= a {
            self.mem.resize(a + 1, 0);
        }
        self.mem[a] = v;
    }

    /// Value of parameter k honoring its mode (immediate returns the raw
    /// operand; position/relative dereference through memory).
    fn param(&mut self, instr: i64, k: usize) -> i64 {
        let raw = self.read(self.ip as i64 + 1 + k as i64);
        match self.mode(instr, k) {
            1 => raw,
            m => {
                let a = self.addr(raw, m);
                self.read(a)
            }
        }
    }

    /// Address parameter k designates for writing (position or relative).
    fn param_dest(&mut self, instr: i64, k: usize) -> i64 {
        let raw = self.read(self.ip as i64 + 1 + k as i64);
        let m = self.mode(instr, k);
        assert!(m != 1, "immediate mode is not a valid write destination");
        self.addr(raw, m)
    }

    fn next_input(&mut self) -> i64 {
        self.inputs.pop_front().expect("program asked for more input")
    }

    /// True when the instruction at ip is opcode 3 (will consume an input).
    fn wants_input(&mut self) -> bool {
        self.read(self.ip as i64) % 100 == 3
    }

    fn feed(&mut self, v: i64) {
        self.inputs.push_back(v);
    }

    /// Execute one instruction; false means the program halted (opcode 99).
    fn step(&mut self) -> bool {
        let instr = self.read(self.ip as i64);
        match instr % 100 {
            1 | 2 => {
                let a = self.param(instr, 0);
                let b = self.param(instr, 1);
                let dest = self.param_dest(instr, 2);
                self.write(dest, if instr % 100 == 1 { a + b } else { a * b });
                self.ip += 4;
            }
            3 => {
                let dest = self.param_dest(instr, 0);
                let v = self.next_input();
                self.write(dest, v);
                self.ip += 2;
            }
            4 => {
                let v = self.param(instr, 0);
                self.out.push(v);
                self.ip += 2;
            }
            5 | 6 => {
                let cond = self.param(instr, 0) != 0;
                let target = self.param(instr, 1);
                let taken = (instr % 100 == 5) == cond;
                self.ip = if taken { target as usize } else { self.ip + 3 };
            }
            7 | 8 => {
                let a = self.param(instr, 0);
                let b = self.param(instr, 1);
                let dest = self.param_dest(instr, 2);
                self.write(dest, i64::from(if instr % 100 == 7 { a < b } else { a == b }));
                self.ip += 4;
            }
            9 => {
                let delta = self.param(instr, 0);
                self.rb += delta;
                self.ip += 2;
            }
            99 => return false,
            other => panic!("unknown opcode {other} at ip {}", self.ip),
        }
        true
    }
}
type Pos = (i64, i64);

/// Movement commands as understood by the repair droid: 1 north, 2 south,
/// 3 west, 4 east. DIRS is indexed by command - 1 (y grows downward on
/// screen, so north decreases y).
const DIRS: [Pos; 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
/// Return command for each command index (north <-> south, west <-> east).
const REVERSE: [i64; 4] = [2, 1, 4, 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tile {
    Wall,
    Open,
    Oxygen,
}

struct Rover {
    cpu: Cpu,
}

impl Rover {
    fn new(prog: &str) -> Self {
        Rover { cpu: Cpu::new(prog) }
    }

    /// Send one movement command and return its status reply: 0 = hit a
    /// wall (position unchanged), 1 = moved, 2 = moved onto the oxygen
    /// system. The droid program loops forever, feeding one command per
    /// opcode-3 and answering with exactly one opcode-4.
    fn send(&mut self, cmd: i64) -> i64 {
        assert!((1..=4).contains(&cmd), "invalid movement command {cmd}");
        self.cpu.feed(cmd);
        while self.cpu.out.is_empty() {
            assert!(self.cpu.step(), "droid program halted mid-move");
        }
        self.cpu.out.remove(0)
    }
}

/// Explore the unknown area with DFS plus backtracking. `map` records every
/// probed cell; `move_to` physically walks the droid from `from` in
/// direction `cmd` and returns its status reply — the explorer guarantees
/// the droid really stands at `from`, backing up along the spanning tree it
/// builds (a reply of 1 there is therefore guaranteed). Exploration keeps
/// going after the oxygen system turns up so the map is complete for the
/// shortest-path BFS. Returns the oxygen location, if any.
fn explore(
    map: &mut HashMap<Pos, Tile>,
    start: Pos,
    mut move_to: impl FnMut(Pos, i64) -> i64,
) -> Option<Pos> {
    map.insert(start, Tile::Open);
    let mut stack: Vec<(Pos, usize)> = vec![(start, 0)];
    let mut oxygen = None;
    while !stack.is_empty() {
        let (pos, dir) = *stack.last().unwrap();
        if dir < DIRS.len() {
            stack.last_mut().unwrap().1 += 1;
            let target = (pos.0 + DIRS[dir].0, pos.1 + DIRS[dir].1);
            if map.contains_key(&target) {
                continue;
            }
            let status = move_to(pos, dir as i64 + 1);
            match status {
                0 => {
                    map.insert(target, Tile::Wall);
                }
                1 => {
                    map.insert(target, Tile::Open);
                }
                2 => {
                    map.insert(target, Tile::Oxygen);
                    oxygen = Some(target);
                }
                other => panic!("unexpected status reply {other}"),
            }
            if status != 0 {
                stack.push((target, 0)); // the droid now stands on target
            }
        } else {
            stack.pop();
            if let Some(&(parent, _)) = stack.last() {
                let delta = (pos.0 - parent.0, pos.1 - parent.1);
                let idx = DIRS.iter().position(|&d| d == delta).expect("child sits next to parent");
                let st = move_to(pos, REVERSE[idx]);
                assert_eq!(st, 1, "backtracking to a known-open parent must succeed");
            }
        }
    }
    oxygen
}

/// Fewest movement commands from `start` to `target` through mapped
/// Open/Oxygen cells. Adjacent open cells are always mutually reachable
/// (either one was probed from the other, or both were probed from a shared
/// neighbor), so plain BFS on the map yields the true minimum.
fn shortest_path(map: &HashMap<Pos, Tile>, start: Pos, target: Pos) -> i64 {
    let mut dist: HashMap<Pos, i64> = HashMap::new();
    dist.insert(start, 0);
    let mut queue: VecDeque<Pos> = VecDeque::new();
    queue.push_back(start);
    while let Some(p) = queue.pop_front() {
        if p == target {
            return dist[&p];
        }
        for &d in &DIRS {
            let n = (p.0 + d.0, p.1 + d.1);
            match map.get(&n) {
                Some(Tile::Open) | Some(Tile::Oxygen) => {
                    if !dist.contains_key(&n) {
                        dist.insert(n, dist[&p] + 1);
                        queue.push_back(n);
                    }
                }
                _ => {}
            }
        }
    }
    panic!("oxygen location not reachable from start")
}

/// Minutes until oxygen fills the whole area: single-source BFS from the
/// oxygen system over Open/Oxygen cells — oxygen spreads one ring per
/// minute, so the answer is the greatest distance any open cell sits at.
/// (BFS pops in nondecreasing distance order, so the last pop carries the
/// maximum.)
fn fill_minutes(map: &HashMap<Pos, Tile>, oxygen: Pos) -> i64 {
    let mut dist: HashMap<Pos, i64> = HashMap::new();
    dist.insert(oxygen, 0);
    let mut queue: VecDeque<Pos> = VecDeque::new();
    queue.push_back(oxygen);
    let mut last = 0;
    while let Some(p) = queue.pop_front() {
        last = dist[&p];
        for &d in &DIRS {
            let n = (p.0 + d.0, p.1 + d.1);
            match map.get(&n) {
                Some(Tile::Open) | Some(Tile::Oxygen) => {
                    if !dist.contains_key(&n) {
                        dist.insert(n, last + 1);
                        queue.push_back(n);
                    }
                }
                _ => {}
            }
        }
    }
    last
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
    let prog = load_input();
    let mut rover = Rover::new(&prog);
    let start: Pos = (0, 0);
    let mut map: HashMap<Pos, Tile> = HashMap::new();
    let oxygen = explore(&mut map, start, |_from, cmd| rover.send(cmd))
        .expect("exploration never reached the oxygen system");
    println!(
        "Part A (fewest moves to the oxygen system): {}",
        shortest_path(&map, start, oxygen)
    );
    println!(
        "Part B (minutes until the area fills with oxygen): {}",
        fill_minutes(&map, oxygen)
    );
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_drawing_maze() {
        // The Part One statement walks through a little maze and draws it.
        // Reconstructed in coordinates (x right, y down), droid starts at
        // (3,1); the final drawing plus narration pins every cell shown:
        //     row 0:    ##        -> walls (3,0) (4,0)
        //     row 1:   #..#       -> wall (2,1), open (3,1)=start, open (4,1), wall (5,1)
        //     row 2:   D.#        -> oxygen (2,2), open (3,2), wall (4,2)
        //     row 3:    #         -> wall (3,3)
        // The reply sequence in the statement (N wall, E open, N/S/E walls,
        // W back, W wall, S open, S wall, W => 2) matches exactly this map,
        // and the oxygen system ends up 2 moves away.
        let start: Pos = (3, 1);
        let oxygen_pos: Pos = (2, 2);
        // Oracle models a sealed area: only the three drawn corridors are
        // open; EVERYTHING else (including off-drawing cells the explorer
        // probes beyond the drawn region) replies wall, so exploration is
        // guaranteed to terminate.
        let open = [(3, 1), (4, 1), (3, 2)];
        let mut map: HashMap<Pos, Tile> = HashMap::new();
        let found = explore(&mut map, start, |from, cmd| {
            let target = (from.0 + DIRS[(cmd - 1) as usize].0, from.1 + DIRS[(cmd - 1) as usize].1);
            if target == oxygen_pos {
                2
            } else if open.contains(&target) {
                1
            } else {
                0
            }
        });
        assert_eq!(found, Some(oxygen_pos));
        // Beyond the drawn region the explorer also probes (1,2) and (2,3);
        // the oracle calls them walls.
        let expected: Vec<(Pos, Tile)> = vec![
            ((3, 1), Tile::Open),
            ((4, 1), Tile::Open),
            ((3, 2), Tile::Open),
            ((2, 2), Tile::Oxygen),
            ((3, 0), Tile::Wall),
            ((4, 0), Tile::Wall),
            ((2, 1), Tile::Wall),
            ((5, 1), Tile::Wall),
            ((4, 2), Tile::Wall),
            ((3, 3), Tile::Wall),
            ((1, 2), Tile::Wall),
            ((2, 3), Tile::Wall),
        ];
        assert_eq!(map.len(), expected.len());
        for (pos, tile) in expected {
            assert_eq!(map.get(&pos), Some(&tile), "cell {pos:?}");
        }
        assert_eq!(shortest_path(&map, start, oxygen_pos), 2);
    }

    #[test]
    fn all_walls_reply_over_the_real_cpu() {
        // Minimal responder: read the command into mem[51], print 0 (wall),
        // then loop forever. The jump needs BOTH params in immediate mode —
        // 1105 = opcode 5, mode digits 1/1 — so it targets literal 0; a bare
        // 105 would put its second operand in position mode and dereference
        // mem[0] instead of jumping home.
        let prog = "3,51,104,0,1105,7,0";
        let mut rover = Rover::new(prog);
        let start: Pos = (0, 0);
        let mut map: HashMap<Pos, Tile> = HashMap::new();
        let found = explore(&mut map, start, |_from, cmd| rover.send(cmd));
        assert_eq!(found, None);
        assert_eq!(map.get(&start), Some(&Tile::Open));
        for &d in &DIRS {
            assert_eq!(map.get(&(d.0, d.1)), Some(&Tile::Wall), "neighbor {d:?}");
        }
        assert_eq!(map.len(), 5);
    }

    #[test]
    fn shortest_path_takes_the_long_way_around() {
        // U-shaped corridor: start (0,0) to (0,2) is Manhattan distance 2
        // but only reachable around the U in 6 moves.
        let open = [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2)];
        let map: HashMap<Pos, Tile> = open.iter().map(|&p| (p, Tile::Open)).collect();
        assert_eq!(shortest_path(&map, (0, 0), (0, 2)), 6);
    }

    #[test]
    fn part_two_statement_spread_example() {
        // The Part Two statement's worked map (x=col, y=row):
        //   row1 #..##   row2 #.#..#   row3 #.O.#   (row0 ## / row4 ### all wall)
        // Oxygen at (2,3); spread hits (1,3)/(3,3) at m1, (1,2)/(3,2) at m2,
        // (1,1)/(4,2) at m3, and (2,1) — reachable only through (1,1) — at
        // m4. Walls need not be in the map; BFS ignores unmapped cells.
        let open = [(1, 1), (2, 1), (1, 2), (3, 2), (4, 2), (1, 3), (3, 3)];
        let mut map: HashMap<Pos, Tile> = open.iter().map(|&p| (p, Tile::Open)).collect();
        map.insert((2, 3), Tile::Oxygen);
        assert_eq!(fill_minutes(&map, (2, 3)), 4);
    }

    #[test]
    fn fill_minutes_on_a_straight_corridor() {
        let open = [(0, 0), (0, 1), (0, 2), (0, 3)];
        let mut map: HashMap<Pos, Tile> = open.iter().map(|&p| (p, Tile::Open)).collect();
        map.insert((0, 3), Tile::Oxygen);
        assert_eq!(fill_minutes(&map, (0, 3)), 3);
        // Only the oxygen system itself: zero minutes.
        let solo: HashMap<Pos, Tile> = [((9, 9), Tile::Oxygen)].iter().copied().collect();
        assert_eq!(fill_minutes(&solo, (9, 9)), 0);
    }
}