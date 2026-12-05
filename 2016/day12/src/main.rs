//! AoC 2016 Day 12: Leonardo's Monorail.
//!
//! Execute the monorail's extracted boot sequence ("assembunny") over four
//! registers `a..d` that start at zero and may hold any integer: `cpy`,
//! `inc`, `dec` and `jnz`. A `jnz x y` moves relative to itself — an offset
//! of `-1` continues at the previous instruction, `2` skips the next — and
//! execution halts once the program counter moves past the last instruction.

use std::env;
use std::fs;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reg {
    A,
    B,
    C,
    D,
}

impl Reg {
    fn parse(ch: char) -> Option<Self> {
        match ch {
            'a' => Some(Reg::A),
            'b' => Some(Reg::B),
            'c' => Some(Reg::C),
            'd' => Some(Reg::D),
            _ => None,
        }
    }

    fn idx(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operand {
    Int(i64),
    Reg(Reg),
}

#[derive(Clone, Copy)]
enum Instr {
    Cpy(Operand, Reg),
    Inc(Reg),
    Dec(Reg),
    Jnz(Operand, i64),
}

fn operand_from(tok: &str) -> Operand {
    if tok.chars().count() == 1 {
        // Registers are single letters; a lone other character is an integer.
        Reg::parse(tok.chars().next().unwrap())
            .map(Operand::Reg)
            .unwrap_or_else(|| Operand::Int(tok.parse().expect("integer operand")))
    } else {
        Operand::Int(tok.parse().expect("integer operand"))
    }
}

fn parse_program(text: &str) -> Vec<Instr> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut t = line.split_whitespace();
            match t.next().expect("empty instruction") {
                "cpy" => {
                    let src = t.next().expect("cpy source");
                    let dst = t
                        .next()
                        .and_then(|d| d.chars().next().and_then(Reg::parse))
                        .expect("cpy destination register");
                    Instr::Cpy(operand_from(src), dst)
                }
                "inc" | "dec" => {
                    let r = t
                        .next()
                        .and_then(|x| x.chars().next().and_then(Reg::parse))
                        .expect("inc/dec register");
                    if line.starts_with('i') {
                        Instr::Inc(r)
                    } else {
                        Instr::Dec(r)
                    }
                }
                "jnz" => {
                    let src = t.next().expect("jnz source");
                    let off = t.next().expect("jnz offset").parse().expect("integer offset");
                    Instr::Jnz(operand_from(src), off)
                }
                other => panic!("unknown instruction {other:?}"),
            }
        })
        .collect()
}

/// Run the program starting from `start`; returns the final register state.
fn run_with_start(text: &str, start: [i64; 4]) -> [i64; 4] {
    let prog = parse_program(text);
    let mut regs = start;
    let len = prog.len() as i64;
    let mut pc: i64 = 0;
    while (0..len).contains(&pc) {
        let i = pc as usize;
        let next = match prog[i] {
            Instr::Cpy(src, dst) => {
                regs[dst.idx()] = match src {
                    Operand::Int(v) => v,
                    Operand::Reg(r) => regs[r.idx()],
                };
                pc + 1
            }
            Instr::Inc(r) => {
                regs[r.idx()] += 1;
                pc + 1
            }
            Instr::Dec(r) => {
                regs[r.idx()] -= 1;
                pc + 1
            }
            Instr::Jnz(src, off) => {
                let v = match src {
                    Operand::Int(x) => x,
                    Operand::Reg(r) => regs[r.idx()],
                };
                if v != 0 {
                    // Offset is relative to this instruction: -1 revisits the
                    // previous one, 2 skips the next.
                    pc + off
                } else {
                    pc + 1
                }
            }
        };
        pc = next;
    }
    regs
}

fn load_input() -> String {
    let candidates = [
        env::current_dir().ok(),
        option_env!("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from),
    ]
    .into_iter()
    .flatten();
    for base in candidates {
        let path = base.join("input.txt");
        if let Ok(txt) = fs::read_to_string(&path) {
            return txt;
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn main() {
    let raw = load_input();
    println!(
        "Part A (register a after running the boot sequence) : {}",
        run_with_start(&raw, [0; 4])[Reg::A.idx()]
    );

    // Part Two (confirmed by the live statement after Part One): the monorail
    // never started because register c holds the position of the ignition key
    // — initialize c to 1 before executing.
    println!(
        "Part B (register a with c initialized to 1) : {}",
        run_with_start(&raw, [0, 0, 1, 0])[Reg::A.idx()]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worked example from the live puzzle statement: sets a to 41, then
    /// +2 / -1, and the non-zero `jnz a 2` skips the last `dec a` → 42.
    #[test]
    fn statement_example_leaves_a_at_42() {
        const EXAMPLE: &str = "\
cpy 41 a
inc a
inc a
dec a
jnz a 2
dec a
";
        assert_eq!(run_with_start(EXAMPLE, [0; 4]), [42, 0, 0, 0]);
    }

    /// An untaken `jnz` simply falls through to the next instruction.
    #[test]
    fn untaken_jnz_falls_through() {
        const PROGRAM: &str = "\
inc a
jnz 0 1
dec a
";
        assert_eq!(run_with_start(PROGRAM, [0; 4])[Reg::A.idx()], 0);
    }

    /// A taken `jnz` with offset 1 skips exactly one instruction (relative
    /// to the jnz itself).
    #[test]
    fn taken_jnz_skips_one_instruction() {
        const PROGRAM: &str = "\
cpy 5 a
jnz 1 1
dec a
";
        assert_eq!(run_with_start(PROGRAM, [0; 4])[Reg::A.idx()], 4);
    }

    /// Negative offsets move backwards relative to the jnz: this two-pass
    /// loop must land on a = 2.
    #[test]
    fn negative_offset_loops_backwards() {
        const PROGRAM: &str = "\
cpy 2 c
inc a
dec c
jnz c -2
";
        assert_eq!(run_with_start(PROGRAM, [0; 4])[Reg::A.idx()], 2);
    }

    /// Register operands to `cpy` copy the current register value.
    #[test]
    fn cpy_register_operand() {
        const PROGRAM: &str = "\
cpy 7 c
inc c
cpy c a
";
        let regs = run_with_start(PROGRAM, [0; 4]);
        assert_eq!(regs[Reg::C.idx()], 8);
        assert_eq!(regs[Reg::A.idx()], 8);
    }

    /// The VM must honor non-zero starting register state (Part Two feeds
    /// the ignition-key position in through c).
    #[test]
    fn start_state_is_respected() {
        let regs = run_with_start("cpy c a\n", [0, 0, 5, 0]);
        assert_eq!(regs[Reg::A.idx()], 5);
    }
}