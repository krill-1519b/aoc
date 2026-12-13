use std::collections::{HashMap, VecDeque};
use std::fs;/// opcode 9 (relative base offset), and zero-filled memory that grows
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
/// Run the arcade cabinet program. Every three outputs specify a screen
/// update: normally a tile (x, y, id) with ids 0 empty, 1 wall, 2 block,
/// 3 paddle, 4 ball — but the special coordinate X=-1, Y=0 carries the new
/// SCORE on the segment display instead of a tile. Whenever the machine
/// reaches an opcode-3 instruction with an empty input queue, `ask` supplies
/// the next joystick value (-1 left, 0 neutral, 1 right) from a snapshot of
/// the current screen. `mem0_patch` overwrites memory[0] before running
/// (2 switches the cabinet from coin-op to free play). `done` is checked
/// after every flushed frame; when it returns true the run stops early and
/// reports the screen plus the latest score.
fn run(
    prog: &str,
    mem0_patch: Option<i64>,
    mut ask: impl FnMut(&HashMap<(i64, i64), i64>) -> i64,
    mut done: impl FnMut(&HashMap<(i64, i64), i64>, i64) -> bool,
) -> (HashMap<(i64, i64), i64>, i64) {
    let mut cpu = Cpu::new(prog);
    if let Some(v) = mem0_patch {
        cpu.write(0, v);
    }
    let mut screen: HashMap<(i64, i64), i64> = HashMap::new();
    let mut score = 0i64;
    let mut halted = false;
    while !halted {
        if done(&screen, score) {
            break;
        }
        if cpu.wants_input() && cpu.inputs.is_empty() {
            let v = ask(&screen);
            cpu.feed(v);
        }
        halted = !cpu.step();
        while cpu.out.len() >= 3 {
            let x = cpu.out.remove(0);
            let y = cpu.out.remove(0);
            let v = cpu.out.remove(0);
            if (x, y) == (-1, 0) {
                score = v;
            } else {
                screen.insert((x, y), v);
            }
        }
        if done(&screen, score) {
            break;
        }
    }
    if halted {
        assert!(cpu.out.is_empty(), "updates must come in complete triples");
    }
    (screen, score)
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
    let (screen, _) = run(&prog, None, |_| unreachable!("the stock program never asks for input"), |_, _| false);
    let blocks = screen.values().filter(|&&id| id == 2).count();
    println!("Part A (block tiles when the game exits): {blocks}");

    // Part B: free play; steer the paddle toward the ball until the last
    // block is broken, then report the score on the segment display. Two
    // traps: an empty screen trivially satisfies "no blocks left", and each
    // block's score triple arrives ~70 instructions AFTER its tile removal
    // (often minutes of game time after the previous score event). Stop only
    // once the board has been clear AND nothing — blocks or score — has
    // changed for a while; plus an absolute tick cap as a hang guard.
    let mut saw_block = false;
    let mut last_score = 0i64;
    let mut last_activity = 0u64;
    let mut tick = 0u64;
    let mut prev_blocks = usize::MAX;
    let (screen, score) = run(
        &prog,
        Some(2),
        |scr| {
            let ball = scr.iter().find(|(_, &id)| id == 4).map(|((x, _), _)| *x);
            let paddle = scr.iter().find(|(_, &id)| id == 3).map(|((x, _), _)| *x);
            match (ball, paddle) {
                (Some(b), Some(p)) => b.cmp(&p) as i64,
                _ => 0,
            }
        },
        |scr, sc| {
            tick += 1;
            let blocks = scr.values().filter(|&&id| id == 2).count();
            if blocks != prev_blocks {
                prev_blocks = blocks;
                last_activity = tick;
            }
            if blocks > 0 {
                saw_block = true;
            }
            if sc != last_score {
                last_score = sc;
                last_activity = tick;
            }
            (saw_block && blocks == 0 && tick - last_activity > 1000) || tick > 50_000_000
        },
    );
    println!("Part B (score after the last block): {score}");
    let rest = screen.values().filter(|&&id| id == 2).count();
    println!("(sanity: blocks remaining at stop: {rest})");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_tile_triple_example() {
        // Statement example sequence 1,2,3,6,5,4 emitted via immediate-mode
        // outputs, plus one extra block at (5,5) to cover block counting.
        let prog = "104,5,104,5,104,2,104,1,104,2,104,3,104,6,104,5,104,4,99";
        let (screen, _) = run(prog, None, |_| unreachable!(), |_, _| false);
        assert_eq!(screen.get(&(5, 5)), Some(&2));
        assert_eq!(screen.get(&(1, 2)), Some(&3)); // horizontal paddle
        assert_eq!(screen.get(&(6, 5)), Some(&4)); // ball
        assert_eq!(screen.values().filter(|&&v| v == 2).count(), 1);
    }

    #[test]
    fn opcode_three_gets_fed_by_ask() {
        // Two literal outputs, then read one input and emit it as the third
        // value completing a tile triple; ask is consulted exactly once.
        let prog = "104,7,104,8,3,50,4,50,99";
        let mut asks = 0;
        let (screen, _) = run(prog, None, |_scr| {
            asks += 1;
            2
        }, |_, _| false);
        assert_eq!(asks, 1);
        assert_eq!(screen.get(&(7, 8)), Some(&2));
    }

    #[test]
    fn score_triple_at_minus_one_zero() {
        // Statement: outputs -1,0,12345 show 12345 on the segment display
        // and draw NO tile at (-1, 0).
        let prog = "104,-1,104,0,104,12345,99";
        let (screen, score) = run(prog, None, |_| unreachable!(), |_, _| false);
        assert_eq!(score, 12345);
        assert!(!screen.contains_key(&(-1, 0)));
        assert!(screen.is_empty());
    }

    #[test]
    fn done_stops_an_infinite_program_early() {
        // Draws one block at (0,0) then loops forever; done fires as soon as
        // a block exists, so run must return instead of hanging.
        let prog = "104,0,104,0,104,2,105,1,0";
        let (screen, score) = run(prog, None, |_| 0, |scr, _| scr.values().any(|&id| id == 2));
        assert_eq!(screen.get(&(0, 0)), Some(&2));
        assert_eq!(score, 0);
    }

    #[test]
    fn mem0_patch_writes_through() {
        let mut cpu = Cpu::new("99");
        cpu.write(0, 2);
        assert_eq!(cpu.read(0), 2);
    }
}