//! AoC 2016 Day 23: Safe Cracking.
//!
//! Run the smashed keypad's logic chip ("assembunny", same architecture as
//! the monorail of day 12) with one new instruction: `tgl x` toggles the
//! instruction x away from itself (positive = forward, negative = backward,
//! exactly like jnz offsets). Toggling swaps one-argument instructions
//! (`inc` ↔ `dec`, every other one-argument instruction becomes `inc`) and
//! two-argument instructions (`jnz` → `cpy`, every other two-argument
//! instruction becomes `jnz`); arguments are untouched. A target outside
//! the program is ignored, a toggle-produced invalid instruction is simply
//! skipped if it is later executed, and an instruction that toggles itself
//! keeps its old behaviour for this pass. Part One feeds the number of eggs
//! (7) into register a; the rest starts at zero. Part Two (live statement
//! after Part One): "colored eggs are still eggs" — recounted, the painting
//! shows 12, and the same code runs again with that entry.

use std::env;
use std::fs;

/// Register index for single letters a..d.
const REG_COUNT: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Operand {
    Int(i64),
    Reg(usize),
}

impl Operand {
    fn value(self, regs: &[i64; REG_COUNT]) -> i64 {
        match self {
            Operand::Int(v) => v,
            Operand::Reg(r) => regs[r],
        }
    }
}

fn operand_from(tok: &str) -> Operand {
    if tok.chars().count() == 1 {
        // Registers are single letters; any other lone character parses as a
        // tiny integer (e.g. `0`).
        match tok.chars().next().unwrap() {
            'a' => Operand::Reg(0),
            'b' => Operand::Reg(1),
            'c' => Operand::Reg(2),
            'd' => Operand::Reg(3),
            _ => Operand::Int(tok.parse().expect("integer operand")),
        }
    } else {
        Operand::Int(tok.parse().expect("integer operand"))
    }
}

#[derive(Clone, Debug)]
struct Instr {
    mnemonic: String,
    args: Vec<Operand>,
}

fn parse_program(text: &str) -> Vec<Instr> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut t = line.split_whitespace();
            let mnemonic = t.next().expect("empty instruction").to_string();
            let args = t.map(operand_from).collect();
            Instr { mnemonic, args }
        })
        .collect()
}

/// Whether an instruction is well-formed. Only toggle products such as
/// `cpy 1 2` (non-register destination) or `inc 5` fail this check and are
/// skipped when executed; `jnz` keeps accepting either operand kind, as in
/// the base monorail architecture.
fn is_valid(instr: &Instr) -> bool {
    match instr.mnemonic.as_str() {
        "inc" | "dec" => instr.args.len() == 1 && matches!(instr.args[0], Operand::Reg(_)),
        "tgl" => instr.args.len() == 1,
        "cpy" => instr.args.len() == 2 && matches!(instr.args[1], Operand::Reg(_)),
        "jnz" => instr.args.len() == 2,
        _ => false,
    }
}

/// In-place inversion per the live statement: one-argument rules flip
/// inc/dec (others become inc), two-argument rules flip jnz/cpy (others
/// become jnz). Arguments stay put.
fn toggle(instr: &mut Instr) {
    instr.mnemonic = match (instr.mnemonic.as_str(), instr.args.len()) {
        ("inc", 1) => "dec".into(),
        (_, 1) => "inc".into(),
        ("jnz", 2) => "cpy".into(),
        (_, 2) => "jnz".into(),
        _ => return,
    };
}

/// Execute the program with the given initial registers; returns the final
/// state. Halts once the program counter leaves [0, len).
fn run(text: &str, start: [i64; REG_COUNT]) -> [i64; REG_COUNT] {
    let mut prog = parse_program(text);
    let mut regs = start;
    let len = prog.len() as i64;
    let mut pc: i64 = 0;
    while (0..len).contains(&pc) {
        let i = pc as usize;
        if !is_valid(&prog[i]) {
            // Toggle-produced garbage is skipped, not executed.
            pc += 1;
            continue;
        }
        let next = match prog[i].mnemonic.as_str() {
            "cpy" => {
                let dst = match prog[i].args[1] {
                    Operand::Reg(r) => r,
                    _ => unreachable!("validity checked"),
                };
                regs[dst] = prog[i].args[0].value(&regs);
                pc + 1
            }
            "inc" => {
                regs[match prog[i].args[0] {
                    Operand::Reg(r) => r,
                    _ => unreachable!("validity checked"),
                }] += 1;
                pc + 1
            }
            "dec" => {
                regs[match prog[i].args[0] {
                    Operand::Reg(r) => r,
                    _ => unreachable!("validity checked"),
                }] -= 1;
                pc + 1
            }
            "jnz" => {
                // The offset may live in a register (toggle products like
                // `jnz 1 a` are legal in the base architecture).
                let off = prog[i].args[1].value(&regs);
                if prog[i].args[0].value(&regs) != 0 {
                    pc + off
                } else {
                    pc + 1
                }
            }
            "tgl" => {
                let target = pc + prog[i].args[0].value(&regs);
                if (0..len).contains(&target) {
                    toggle(&mut prog[target as usize]);
                }
                // Even a self-toggle only takes effect the next time the
                // instruction is reached; advance unconditionally.
                pc + 1
            }
            _ => unreachable!("validity checked"),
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

    // Part One (live statement): the electronics place the keypad entry
    // (the number of eggs, 7) in register a, run the code, and send the
    // value left in register a to the safe.
    println!(
        "Part A (register a sent to the safe) : {}",
        run(&raw, [7, 0, 0, 0])[0]
    );

    // Part Two (live statement after Part One): "colored eggs are still
    // eggs. Now you count 12." — rerun the identical code with that entry.
    println!(
        "Part B (register a with the recounted 12 eggs) : {}",
        run(&raw, [12, 0, 0, 0])[0]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worked example from the live puzzle statement (seven lines): a
    /// starts at 2, the two chained tgl rewrites rewrite line 4 into
    /// `inc a` (a → 3) and line 5 into `jnz 1 a`, which then jumps three
    /// instructions ahead — off the end of the program. Final a is 3.
    #[test]
    fn statement_example_tgl_chain_leaves_a_at_3() {
        const EXAMPLE: &str = "\
cpy 2 a
tgl a
tgl a
tgl a
cpy 1 a
dec a
dec a
";
        assert_eq!(run(EXAMPLE, [0; REG_COUNT])[0], 3);
    }

    /// A self-toggle (a = 0 targets its own line) must NOT execute the
    /// freshly-created instruction in the same pass: here `tgl a` becomes
    /// `inc a` too late, so the following `dec a` wins.
    #[test]
    fn self_toggle_not_executed_this_pass() {
        const PROGRAM: &str = "\
tgl a
dec a
";
        assert_eq!(run(PROGRAM, [0; REG_COUNT])[0], -1);
    }

    /// Toggling an instruction outside the program does nothing, and the
    /// program still halts by walking off the end.
    #[test]
    fn out_of_range_target_is_ignored() {
        const PROGRAM: &str = "\
tgl d
";
        assert_eq!(run(PROGRAM, [0, 0, 0, 5]), [0, 0, 0, 5]);
    }

    /// A toggle product that is invalid (`inc 9`, born from `tgl 9`) is
    /// skipped rather than executed when later reached.
    #[test]
    fn invalid_toggle_product_is_skipped() {
        const PROGRAM: &str = "\
tgl 2
cpy 1 d
tgl 9
";
        // Line 0 flips line 2 into `inc 9`; line 2 is then skipped.
        assert_eq!(run(PROGRAM, [0; REG_COUNT]), [0, 0, 0, 1]);
    }

    /// Plain assembunny without tgl still behaves as on day 12.
    #[test]
    fn plain_monorail_program_unchanged() {
        const PROGRAM: &str = "\
cpy 41 a
inc a
inc a
dec a
jnz a 2
dec a
";
        assert_eq!(run(PROGRAM, [0; REG_COUNT])[0], 42);
    }

    /// Real-input anchor (Part One): eggs = 7. Cross-checked against an
    /// independent Node VM over the same input.
    #[test]
    fn real_input_sends_12663_with_seven_eggs() {
        assert_eq!(run(&load_input(), [7, 0, 0, 0])[0], 12663);
    }

    /// Real-input anchor (Part Two): recount gives 12 eggs. The loop work
    /// swells enough that the live statement promises the prototype
    /// computer "begins to overheat". Cross-checked as above.
    #[test]
    fn real_input_sends_479009223_with_twelve_eggs() {
        assert_eq!(run(&load_input(), [12, 0, 0, 0])[0], 479_009_223);
    }
}