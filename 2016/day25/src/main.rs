//! AoC 2016 Day 25 "Clock Signal" (fetched variant).
//!
//! Asm-bunny plus `out x` (transmit an integer or a register value as the next
//! clock-signal sample). One dialect quirk, pinned by the layout: `jnz`
//! offsets count from the CURRENT line (0-indexed) — an instruction at line L
//! with offset o jumps to line L+o, not L+1+o. Under that reading all eleven
//! conditional jumps land on the targets the surrounding layout demands (e.g.
//! lines 3–5 form the inner `inc d / dec b / jnz b -2` loop only if `-2`
//! returns to line 3); under the classic reading every jump is displaced by
//! one line and the program degenerates immediately.
//!
//! Behaviour (hand-traced, pinned by the tests below):
//!   * lines 1–8 latch d = a + 170*15 = a + 2550 exactly once, then set a = d;
//!   * each following round (entered at line 10 with b = V, a = 0) halves
//!     (a = V/2 floored) and transmits the dropped parity bit V mod 2;
//!   * when the halved a reaches 0 the program reloads a = d, so the emitted
//!     stream is the periodic repetition of the binary expansion of
//!     B = a0 + 2550, least significant bit first, forever.
//!
//! Part One asks for the lowest positive a0 whose emitted stream is exactly
//! 0, 1, 0, 1, … repeating forever. The checker therefore simulates several
//! full periods (period starts are the reload events where register `a`
//! returns to the latched `d`) and asserts every emitted sample equals its
//! index mod 2.

use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reg {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
}

impl Reg {
    fn parse(tok: &str) -> Self {
        assert_eq!(tok.len(), 1, "register operand must be one letter: {tok:?}");
        match tok.as_bytes()[0] {
            b'a' => Reg::A,
            b'b' => Reg::B,
            b'c' => Reg::C,
            b'd' => Reg::D,
            other => panic!("unknown register {other:?}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Opnd {
    Int(i64),
    Reg(Reg),
}

impl Opnd {
    fn parse(tok: &str) -> Self {
        if let Ok(n) = tok.parse::<i64>() {
            Opnd::Int(n)
        } else {
            Opnd::Reg(Reg::parse(tok))
        }
    }

    fn get(&self, r: &[i64; 4]) -> i64 {
        match self {
            Opnd::Int(n) => *n,
            Opnd::Reg(x) => r[*x as usize],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Cpy(Opnd, Reg),
    Inc(Reg),
    Dec(Reg),
    Jnz(Opnd, isize),
    Out(Opnd),
}

fn parse_program(text: &str) -> Vec<Op> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut w = line.split_whitespace();
            let m = w.next().expect("empty line in program");
            match m {
                "cpy" => Op::Cpy(
                    Opnd::parse(w.next().expect("cpy x")),
                    Reg::parse(w.next().expect("cpy y")),
                ),
                "inc" => Op::Inc(Reg::parse(w.next().expect("inc x"))),
                "dec" => Op::Dec(Reg::parse(w.next().expect("dec x"))),
                "jnz" => Op::Jnz(
                    Opnd::parse(w.next().expect("jnz cond")),
                    w.next().expect("jnz off").parse().expect("jnz offset"),
                ),
                "out" => Op::Out(Opnd::parse(w.next().expect("out x"))),
                other => panic!("unknown opcode {other:?}"),
            }
        })
        .collect()
}

struct State {
    regs: [i64; 4],
    pc: usize,
}

/// Executes one instruction. `jnz` jumps to line + offset (offset counted
/// from the current line; see the module note).
fn step(st: &mut State, code: &[Op], outs: &mut Vec<i64>) {
    let line = st.pc;
    st.pc = match &code[line] {
        Op::Cpy(x, y) => {
            st.regs[*y as usize] = x.get(&st.regs);
            line + 1
        }
        Op::Inc(y) => {
            st.regs[*y as usize] += 1;
            line + 1
        }
        Op::Dec(y) => {
            st.regs[*y as usize] -= 1;
            line + 1
        }
        Op::Jnz(c, off) => {
            if c.get(&st.regs) != 0 {
                line.wrapping_add_signed(*off)
            } else {
                line + 1
            }
        }
        Op::Out(x) => {
            outs.push(x.get(&st.regs));
            line + 1
        }
    };
}

/// Simulates the program from `a` for exactly `max_steps` steps and records
/// every transmitted sample.
///
/// Period boundaries are the reload events: register `a` equals the latched
/// `d` right after `cpy d a` runs, and in between the halving chain keeps
/// `a` strictly below `d`. The equality is therefore observed as a
/// transient; its rising edges AFTER the first sample emitted mark the
/// period starts (the latch's initial one-line coincidence `d = a` at the
/// very start is gated out by the empty-sample check).
pub struct Trace {
    pub outs: Vec<i64>,
    pub steps: u64,
    pub d_value: i64,
    /// Sample counts at which each post-first-sample reload completed; the
    /// difference between consecutive entries is the period length.
    pub outs_at_cycle_start: Vec<usize>,
    /// A transmitted sample broke the 0,1,0,1,… requirement — the simulated
    /// stream cannot be the eternal clock, whatever comes later.
    pub violated: bool,
}

impl Trace {
    /// True iff at least two full periods were observed, every emitted sample
    /// equals index mod 2 (0, 1, 0, 1, …), and the observation covers at
    /// least two whole periods after the first boundary — enough, because
    /// after the first reload the state at the boundary is identical every
    /// time, so all later periods repeat bit-for-bit.
    pub fn produces_clock(&self) -> bool {
        if self.violated || self.outs_at_cycle_start.len() < 2 {
            return false;
        }
        let period = self.outs_at_cycle_start[1] - self.outs_at_cycle_start[0];
        if period == 0 {
            return false;
        }
        self.outs.len() >= self.outs_at_cycle_start[0] + 2 * period
    }
}

fn trace(code: &[Op], a: i64, max_steps: u64) -> Trace {
    let mut st = State {
        regs: [a, 0, 0, 0],
        pc: 0,
    };
    let mut tr = Trace {
        outs: Vec::new(),
        steps: 0,
        d_value: 0,
        outs_at_cycle_start: Vec::new(),
        violated: false,
    };
    let mut prev_a_eq_d = st.regs[Reg::A as usize] == st.regs[Reg::D as usize];
    for _ in 0..max_steps {
        step(&mut st, code, &mut tr.outs);
        tr.steps += 1;
        // Sample k must equal k mod 2 in the target clock stream.
        if let Some(&last) = tr.outs.last() {
            let k = tr.outs.len() as i64 - 1;
            if last != k % 2 {
                tr.violated = true;
            }
        }
        tr.d_value = st.regs[Reg::D as usize];
        let a_eq_d = st.regs[Reg::A as usize] == st.regs[Reg::D as usize];
        if a_eq_d && !prev_a_eq_d && !tr.outs.is_empty() {
            tr.outs_at_cycle_start.push(tr.outs.len());
        }
        prev_a_eq_d = a_eq_d;
    }
    tr
}

fn lowest_clock_a(code: &[Op], step_cap: u64) -> Option<i64> {
    let mut a = 0;
    loop {
        a += 1;
        if trace(code, a, step_cap).produces_clock() {
            return Some(a);
        }
    }
}

fn load_input() -> String {
    for base in [std::path::Path::new("."), std::path::Path::new(env!("CARGO_MANIFEST_DIR"))] {
        let p: PathBuf = base.join("input.txt");
        if p.is_file() {
            return fs::read_to_string(&p).expect("read input.txt");
        }
    }
    panic!("input.txt not found (cwd or manifest dir)");
}

fn main() {
    let code = parse_program(&load_input());
    // 200k steps ≫ two full periods for any plausible seed (period = bit
    // length of a+2550, at most a few dozen here).
    let a = lowest_clock_a(&code, 200_000).expect("no clock seed");
    println!("Part A (lowest a giving an endless 0,1,0,1,… clock) : {a}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: u64 = 200_000;

    fn prog() -> Vec<Op> {
        parse_program(&load_input())
    }

    /// Fetched program is 30 lines; pin the parses around the non-canonical
    /// jump convention and the constants that drive the latch (170, 15).
    #[test]
    fn pin_parsed_program_shape() {
        let p = prog();
        assert_eq!(p.len(), 30);
        assert_eq!(p[0], Op::Cpy(Opnd::Reg(Reg::A), Reg::D));
        assert_eq!(p[1], Op::Cpy(Opnd::Int(15), Reg::C));
        assert_eq!(p[2], Op::Cpy(Opnd::Int(170), Reg::B));
        assert_eq!(p[5], Op::Jnz(Opnd::Reg(Reg::B), -2));
        assert_eq!(p[7], Op::Jnz(Opnd::Reg(Reg::C), -5));
        assert_eq!(p[8], Op::Cpy(Opnd::Reg(Reg::D), Reg::A));
        assert_eq!(p[27], Op::Out(Opnd::Reg(Reg::B)));
        assert_eq!(p[28], Op::Jnz(Opnd::Reg(Reg::A), -19));
        assert_eq!(p[29], Op::Jnz(Opnd::Int(1), -21));
    }

    /// a = 1: the latch computes d = 1 + 170*15 = 2551. 2551 = 0b100111111111,
    /// so the first emitted samples (LSB first) are 1, 1, 1, 0, 1, …
    /// Pins both the double-loop arithmetic and the line+offset jump rule.
    #[test]
    fn pin_latch_value_and_first_bits_for_a1() {
        let t = trace(&prog(), 1, STEPS);
        assert_eq!(t.d_value, 2551);
        assert!(t.outs.starts_with(&[1, 1, 1, 0, 1, 1, 1]));
        assert!(!t.produces_clock());
    }

    /// a = 2: B = 2552 = 0b1001111111000 -> leading samples 0, 0, 0 (not a
    /// clock: the second sample must be 1).
    #[test]
    fn pin_reject_pattern_for_a2() {
        let t = trace(&prog(), 2, STEPS);
        assert_eq!(t.d_value, 2552);
        assert!(t.outs.starts_with(&[0, 0, 0, 1, 1, 1]));
        assert!(!t.produces_clock());
    }

    /// a = 180: B = 2730 = 0b101010101010 — twelve alternating bits, period 12,
    /// so the stream is 0,1,0,1,… across the wrap as well. Reload boundaries
    /// are recorded at sample indices 12, 24, … (the pre-first-sample latch
    /// transient must not count).
    #[test]
    fn pin_clock_seed_180() {
        let t = trace(&prog(), 180, STEPS);
        assert_eq!(t.d_value, 2730);
        assert!(!t.violated);
        assert_eq!(&t.outs_at_cycle_start[..2], &[12, 24]);
        let expected: Vec<i64> = (0..24).map(|k| (k % 2) as i64).collect();
        assert_eq!(&t.outs[..24], &expected);
        assert!(t.produces_clock());
    }

    /// The actual answer: the lowest positive a producing the eternal clock.
    /// Cross-checked against an independent Node implementation of the same
    /// VM over the same input file (see commit message / local notes).
    #[test]
    fn pin_lowest_clock_a_is_180() {
        assert_eq!(lowest_clock_a(&prog(), STEPS), Some(180));
    }
}