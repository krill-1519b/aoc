use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

/// Intcode computer with position/immediate/relative parameter modes,
/// opcode 9 (relative base offset), and zero-filled memory that grows
/// on demand beyond the initial program. Same core as 2019 day 9, but
/// inputs arrive lazily via `feed` so the hull-painting robot can react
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

/// Directions clockwise from north: 0 up, 1 right, 2 down, 3 left.
const DIRS: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// Run the hull-painting robot: every panel starts black except optionally
/// the starting panel (white, per Part Two), and the robot starts at (0,0)
/// facing up. Returns (panels painted at least once, final white panel set,
/// final position, final direction).
fn paint_robot(prog: &str, white_start: bool) -> (usize, HashMap<(i64, i64), bool>, (i64, i64), usize) {
    let mut cpu = Cpu::new(prog);
    let mut panels: HashMap<(i64, i64), bool> = HashMap::new();
    if white_start {
        panels.insert((0, 0), true);
    }
    let mut painted: HashSet<(i64, i64)> = HashSet::new();
    let mut pos = (0i64, 0i64);
    let mut dir = 0usize;
    let mut halted = false;
    while !halted {
        if cpu.wants_input() {
            cpu.feed(*panels.get(&pos).unwrap_or(&false) as i64);
        }
        halted = !cpu.step();
        while cpu.out.len() >= 2 {
            let paint = cpu.out.remove(0);
            let turn = cpu.out.remove(0);
            painted.insert(pos);
            panels.insert(pos, paint == 1);
            dir = if turn == 0 { (dir + 3) % 4 } else { (dir + 1) % 4 };
            pos = (pos.0 + DIRS[dir].0, pos.1 + DIRS[dir].1);
        }
    }
    // Outputs always arrive as complete pairs inside the loop above; a halt
    // instruction emits nothing, so nothing should remain queued here.
    assert!(cpu.out.is_empty(), "robot outputs must come in paint/turn pairs");
    let white: HashMap<(i64, i64), bool> = panels.into_iter().filter(|&(_, w)| w).collect();
    (painted.len(), white, pos, dir)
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
    let (n_painted, _, _, _) = paint_robot(&prog, false);
    println!("Part A (panels painted at least once): {n_painted}");
    let (_, white, _, _) = paint_robot(&prog, true);
    assert!(!white.is_empty(), "identifier must paint something");
    let (minx, maxx) = (white.keys().map(|p| p.0).min().unwrap(), white.keys().map(|p| p.0).max().unwrap());
    let (miny, maxy) = (white.keys().map(|p| p.1).min().unwrap(), white.keys().map(|p| p.1).max().unwrap());
    println!("Part B (registration identifier):");
    for y in miny..=maxy {
        let row: String = (minx..=maxx)
            .map(|x| if white.contains_key(&(x, y)) { '#' } else { ' ' })
            .collect();
        println!("{row}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_trace_example() {
        // Synthesized from the Day 11 statement's worked trace: output pairs
        // (1,0) (0,0) (1,0) (1,0) (0,1) (1,0) (1,0), then halt. Opcode 104
        // (immediate mode) emits; the robot never needs camera input here.
        let prog = "104,1,104,0,104,0,104,0,104,1,104,0,104,1,104,0,104,0,104,1,104,1,104,0,104,1,104,0,99";
        let (n, white, pos, dir) = paint_robot(prog, false);
        assert_eq!(n, 6, "statement: 6 panels painted at least once");
        // Final white panels (start panel got repainted black mid-trace).
        let mut whites: Vec<_> = white.keys().copied().collect();
        whites.sort();
        assert_eq!(whites, vec![(-1, 1), (0, 1), (1, -1), (1, 0)]);
        // Robot ended one panel west of (1,-1), facing left (west).
        assert_eq!(pos, (0, -1));
        assert_eq!(dir, 3);
    }

    #[test]
    fn camera_reflects_start_panel_color() {
        // Program echoes its single camera input, then outputs turn=0:
        //   3,20   -> store input at address 20 (past the halt, so it can't
        //             clobber the instruction stream)
        //   4,20   -> print mem[20] (position mode)
        //   104,0  -> print 0
        //   99
        // Black start: camera sees 0 -> paints black. White start: camera
        // sees 1 -> pair (1,0) keeps the start panel white. Either way the
        // robot turns left (up -> west) and moves to (-1,0).
        let prog = "3,20,4,20,104,0,99";
        let (n, white, pos, _) = paint_robot(prog, false);
        assert_eq!((n, white.len(), pos), (1, 0, (-1, 0)));
        let (n, white, pos, _) = paint_robot(prog, true);
        assert_eq!((n, white.len(), pos), (1, 1, (-1, 0)));
        assert!(white.contains_key(&(0, 0)));
    }
}