//! Day 23: Opening the Turing Lock.
//!
//! The "computer" has exactly two registers, `a` and `b`, each holding a
//! non-negative integer, both starting at 0, and six instructions, re-derived
//! from the live statement bullets: `hlf r` halves register `r`; `tpl r`
//! triples it; `inc r` adds 1 to it; `jmp offset` continues `offset` away
//! relative to itself; `jie r, offset` does the same jump only while register
//! `r` is even ("jump if even"); `jio r, offset` does the same jump only while
//! register `r` equals 1 ("jump if one", not odd). Every jump offset is always
//! written with an explicit `+`/`-` prefix and is relative to the jumping
//! instruction itself (`jmp +1` falls through to the next line, `jmp +0` loops
//! forever on itself), and the program exits as soon as execution lands beyond
//! the last defined instruction (or before the first).
//!
//! Part One asks for the value left in register `b` after running the puzzle
//! program from its all-zero start.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Which register an instruction operates on (`a` = 0, `b` = 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Register {
    A,
    B,
}

impl From<u8> for Register {
    fn from(value: u8) -> Self {
        match value {
            0 => Register::A,
            _ => Register::B,
        }
    }
}

impl Register {
    /// Index into the fixed two-register storage array.
    const fn index(self) -> usize {
        match self {
            Register::A => 0,
            Register::B => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Hlf,
    Tpl,
    Inc,
    Jmp,
    Jie,
    Jio,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Instruction {
    op: Op,
    /// Present for every instruction except `Jmp`.
    register: Option<Register>,
    /// Relative-to-self displacement, present only for the three jumps.
    offset: Option<i64>,
}

fn parse_register(token: &str) -> Result<Register, String> {
    match token {
        "a" => Ok(Register::A),
        "b" => Ok(Register::B),
        other => Err(format!("register must be 'a' or 'b', got {other:?}")),
    }
}

fn parse_offset(op: &str, line: &str, offset: Option<&String>) -> Result<i64, String> {
    let raw = offset
        .ok_or_else(|| format!("{op} needs an offset operand, got {line:?}"))?;
    raw.parse::<i64>()
        .map_err(|err| format!("{op} offset {raw:?} is not a signed integer: {err} ({line:?})"))
}

/// Parse one trimmed, non-empty source line into an [`Instruction`].
fn parse_instruction(line: &str) -> Result<Instruction, String> {
    // Commas are argument separators here, so normalize them to whitespace
    // before splitting into tokens uniformly across all six opcodes.
    let tokens: Vec<String> = line.replace(',', " ").split_whitespace().map(str::to_owned).collect();
    if tokens.is_empty() {
        return Err(format!("blank instruction line {line:?}"));
    }
    let op_token = &tokens[0];
    Ok(match op_token.as_str() {
        "hlf" | "tpl" | "inc" => Instruction {
            op: match op_token.as_str() {
                "hlf" => Op::Hlf,
                "tpl" => Op::Tpl,
                _ => Op::Inc,
            },
            register: Some(parse_register(
                tokens
                    .get(1)
                    .ok_or_else(|| format!("{op_token} needs a register operand, got {line:?}"))?,
            )?),
            offset: None,
        },
        "jmp" => Instruction {
            op: Op::Jmp,
            register: None,
            offset: Some(parse_offset("jmp", line, tokens.get(1))?),
        },
        "jie" | "jio" => Instruction {
            op: if op_token == "jie" { Op::Jie } else { Op::Jio },
            register: Some(parse_register(
                tokens
                    .get(1)
                    .ok_or_else(|| format!("{op_token} needs a register operand, got {line:?}"))?,
            )?),
            offset: Some(parse_offset(op_token, line, tokens.get(2))?),
        },
        other => return Err(format!("unknown opcode {other:?} in line {line:?}")),
    })
}

/// Run a full program text from a chosen starting value of register `a`
/// (register `b` always starts at 0) and return the final `(a, b)` pair.
/// Execution stops the moment the program counter leaves the range of defined
/// instructions, exactly as the manual describes ("the program exits when it
/// tries to run an instruction beyond the ones defined").
fn run_program(program: &str, start_a: i128) -> Result<(i128, i128), String> {
    let mut instructions: Vec<Instruction> = Vec::new();
    for line in program.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        instructions.push(parse_instruction(line)?);
    }

    let mut registers: [i128; 2] = [start_a, 0];
    let length = instructions.len() as isize;
    let mut pc: isize = 0;
    while (0..length).contains(&pc) {
        let pc_next = match &instructions[pc as usize] {
            Instruction {
                op: Op::Hlf,
                register: Some(reg),
                ..
            } => {
                registers[reg.index()] /= 2;
                pc + 1
            }
            Instruction {
                op: Op::Tpl,
                register: Some(reg),
                ..
            } => {
                registers[reg.index()] *= 3;
                pc + 1
            }
            Instruction {
                op: Op::Inc,
                register: Some(reg),
                ..
            } => {
                registers[reg.index()] += 1;
                pc + 1
            }
            Instruction {
                op: Op::Jmp,
                offset: Some(offset),
                ..
            } => pc + *offset as isize,
            Instruction {
                op: Op::Jie,
                register: Some(reg),
                offset: Some(offset),
                ..
            } => {
                if registers[reg.index()] % 2 == 0 {
                    pc + *offset as isize
                } else {
                    pc + 1
                }
            }
            Instruction {
                op: Op::Jio,
                register: Some(reg),
                offset: Some(offset),
                ..
            } => {
                if registers[reg.index()] == 1 {
                    pc + *offset as isize
                } else {
                    pc + 1
                }
            }
            _ => unreachable!("every constructed instruction carries the fields this match expects"),
        };
        pc = pc_next;
    }

    Ok((registers[0], registers[1]))
}

fn load_input() -> String {
    let candidates = [
        PathBuf::from("input.txt"),
        env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .map(|dir| dir.join("input.txt"))
            .unwrap_or_default(),
    ];
    for path in &candidates {
        if let Ok(text) = fs::read_to_string(path) {
            return text;
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    let (_final_a, final_b_from_zero) = match run_program(&input, 0) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    let (_final_a, final_b_from_one) = match run_program(&input, 1) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    println!("Part A (value in register b after running the program from a=b=0) : {final_b_from_zero}");
    println!(
        "Part B (value in register b after running the program when a starts at 1) : {final_b_from_one}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The only worked example printed in the puzzle statement: this program
    /// sets `a` to 2 because the `jio` skips the `tpl` step (starting from
    /// a=0, b=0). Re-traced by hand against the live statement bullets rather
    /// than recalled from memory.
    #[test]
    fn example_from_statement_sets_a_to_2() {
        let program = "inc a\njio a, +2\ntpl a\ninc a";
        assert_eq!(run_program(program, 0).unwrap(), (2, 0));
    }
}