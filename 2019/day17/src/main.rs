use std::collections::{VecDeque};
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
/// Run the ASCII program until it halts or asks for input (camera-only
/// mode), returning every emitted value.
fn camera_output(program: &str) -> Vec<i64> {
    let mut cpu = Cpu::new(program);
    const STEP_CAP: u64 = 100_000_000;
    let mut steps = 0u64;
    loop {
        if steps >= STEP_CAP {
            eprintln!("warning: step cap reached; output may be truncated");
            break;
        }
        if !cpu.step() {
            break;
        }
        steps += 1;
        if cpu.wants_input() && cpu.inputs.is_empty() {
            break;
        }
    }
    cpu.out
}

/// Chunk the output stream into rows at each newline (10). A trailing
/// partial line (no final newline) still becomes a row.
fn parse_view(out: &[i64]) -> Vec<Vec<char>> {
    let mut rows: Vec<Vec<char>> = Vec::new();
    let mut cur = String::new();
    for &v in out {
        assert!(v >= 0, "output {v} is negative");
        let c = char::from_u32(v as u32).unwrap_or_else(|| panic!("output {v} is not a character"));
        if c == '\n' {
            rows.push(cur.chars().collect());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        rows.push(cur.chars().collect());
    }
    rows
}

/// Scaffold intersections: non-'.' cells whose four orthogonal neighbors
/// all exist and are also non-'.'. The robot glyph sits on a scaffold and
/// counts as one. Returns (column, row) with 0-based indices.
fn intersections(rows: &[Vec<char>]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '.' {
                continue;
            }
            let solid = |dx: isize, dy: isize| -> bool {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx < 0 || ny < 0 {
                    return false;
                }
                rows
                    .get(ny as usize)
                    .and_then(|r| r.get(nx as usize))
                    .is_some_and(|&nc| nc != '.')
            };
            if solid(-1, 0) && solid(1, 0) && solid(0, -1) && solid(0, 1) {
                found.push((x, y));
            }
        }
    }
    found
}

fn alignment_sum(rows: &[Vec<char>]) -> i64 {
    intersections(rows)
        .iter()
        .map(|&(x, y)| (x * y) as i64)
        .sum()
}

/// Movement program for the wake-up mode, verified to visit every scaffold
/// cell of this puzzle's input while staying on it (330 steps, 320/320
/// cells, ending at (44,38)). Limits from the statement: the main routine
/// and each movement function hold at most 20 characters.
const MAIN_ROUTINE: &str = "A,B,A,C,B,C,B,A,C,B";
const FUNCTION_A: &str = "L,10,L,6,R,10";
const FUNCTION_B: &str = "R,6,R,8,R,8,L,6,R,8";
const FUNCTION_C: &str = "L,10,R,8,R,8,L,10";

/// Queue each line as ASCII codes terminated by newline (10), per the
/// wake-up protocol.
fn feed_lines(cpu: &mut Cpu, lines: &[&str]) {
    for line in lines {
        for &b in line.as_bytes() {
            cpu.feed(b as i64);
        }
        cpu.feed(10);
    }
}

/// Run `cpu` to halt with `lines` preloaded; returns every emitted value.
fn run_to_halt(mut cpu: Cpu, lines: &[&str]) -> Vec<i64> {
    feed_lines(&mut cpu, lines);
    const STEP_CAP: u64 = 100_000_000;
    let mut steps = 0u64;
    loop {
        if !cpu.step() {
            break;
        }
        steps += 1;
        if steps >= STEP_CAP {
            panic!("step cap reached before the program halted");
        }
        if cpu.wants_input() && cpu.inputs.is_empty() {
            panic!(
                "program asked for more input than supplied (ip {}, {} outputs so far)",
                cpu.ip,
                cpu.out.len()
            );
        }
    }
    cpu.out
}

/// Drive the wake-up program with the verified routines and report the dust
/// count: the single final, non-ASCII output value.
fn part2_dust(program: &str) -> i64 {
    let mut cpu = Cpu::new(program);
    cpu.mem[0] = 2; // force wake-up mode, per the statement
    let out = run_to_halt(
        cpu,
        &[MAIN_ROUTINE, FUNCTION_A, FUNCTION_B, FUNCTION_C, "n"],
    );
    let dust = *out.last().expect("wake-up program produced no output");
    assert!(
        !(32..=126).contains(&dust),
        "last output {dust} is printable text, not a dust count"
    );
    dust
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
    let program = load_input();
    let out = camera_output(&program);
    let rows = parse_view(&out);
    for row in &rows {
        println!("{}", row.iter().collect::<String>());
    }
    println!(
        "Part A (sum of alignment parameters): {}",
        alignment_sum(&rows)
    );
    println!("Part B (space dust collected): {}", part2_dust(&program));
}#[cfg(test)]
mod tests {
    use super::*;

    fn grid(text: &str) -> Vec<Vec<char>> {
        text.lines().map(|l| l.chars().collect()).collect()
    }

    #[test]
    fn statement_example_alignment() {
        // The Part One statement's worked view; its marked intersections are
        // (2,2), (2,4), (6,4), (10,4) with parameters 4, 8, 24, 40.
        let rows = grid(
            "\
..#..........
..#..........
#######...###
#.#...#...#.#
#############
..#...#...#..
..#####...^..",
        );
        let mut got = intersections(&rows);
        got.sort();
        assert_eq!(got, vec![(2, 2), (2, 4), (6, 4), (10, 4)]);
        assert_eq!(alignment_sum(&rows), 76);
    }

    #[test]
    fn robot_glyph_counts_as_scaffold() {
        // A plus sign centered on the robot: the center is an intersection
        // even though its glyph is not '#'.
        let rows = grid(
            "\
.#.
#^#
.#.",
        );
        assert_eq!(intersections(&rows), vec![(1, 1)]);
        assert_eq!(alignment_sum(&rows), 1);
    }

    #[test]
    fn edges_and_ragged_rows_cannot_form_intersections() {
        // Corner/edge cells lack a neighbor row or column -> never solid.
        let rows = grid("#\n#\n#");
        assert!(intersections(&rows).is_empty());
        // Ragged rows: a cell past a short row's end has no neighbor there.
        let rows = grid("##\n####");
        assert!(intersections(&rows).is_empty());
    }

    #[test]
    fn parse_view_splits_on_newlines_and_keeps_partial_tail() {
        let out: Vec<i64> = b"ab\ncd\n".iter().map(|&b| b as i64).collect();
        let rows = parse_view(&out);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], vec!['a', 'b']);
        assert_eq!(rows[1], vec!['c', 'd']);
        // No trailing newline: the partial line is still a row.
        let out2: Vec<i64> = b"x\ny".iter().map(|&b| b as i64).collect();
        let rows2 = parse_view(&out2);
        assert_eq!(rows2.len(), 2);
        assert_eq!(rows2[1], vec!['y']);
    }

    #[test]
    fn wakeup_routines_respect_statement_limits() {
        // Main routine and each movement function: at most 20 characters.
        assert!(MAIN_ROUTINE.len() <= 20, "main routine too long");
        for f in [FUNCTION_A, FUNCTION_B, FUNCTION_C] {
            assert!(f.len() <= 20, "function too long: {f}");
            for tok in f.split(',') {
                assert!(
                    tok == "L" || tok == "R" || tok.parse::<u32>().is_ok(),
                    "bad token {tok:?} in {f}"
                );
            }
        }
        for call in MAIN_ROUTINE.split(',') {
            assert!(matches!(call, "A" | "B" | "C"), "bad call {call:?}");
        }
    }

    #[test]
    fn feed_lines_encodes_bytes_and_newline_terminators() {
        // Each line becomes its ASCII codes followed by 10 (newline).
        let mut cpu = Cpu::new("99");
        feed_lines(&mut cpu, &["AB", "C"]);
        assert_eq!(cpu.inputs, VecDeque::from(vec![65, 66, 10, 67, 10]));
    }

    #[test]
    fn run_to_halt_feeds_inputs_and_collects_output() {
        // Toy program: double its single input (scratch at 60+ keeps operand
        // slots from aliasing data cells): 3,60 / 1,60,60,61 / 4,61 / 99
        let prog = "3,60,1,60,60,61,4,61,99";
        let out = run_to_halt(Cpu::new(prog), &["5"]);
        assert_eq!(out, vec![106]); // '5' = 53, doubled
    }
}