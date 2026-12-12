use std::env;
use std::fs;

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Addr,
    Addi,
    Mulr,
    Muli,
    Setr,
    Seti,
    Gtrr,
    Eqrr,
}

#[derive(Clone, Copy)]
struct Ins {
    op: Op,
    a: i64,
    b: i64,
    c: usize,
}

struct Prog {
    /// Register the instruction pointer is bound to.
    ip_reg: usize,
    ins: Vec<Ins>,
}

fn parse_op(name: &str) -> Op {
    match name {
        "addr" => Op::Addr,
        "addi" => Op::Addi,
        "mulr" => Op::Mulr,
        "muli" => Op::Muli,
        "setr" => Op::Setr,
        "seti" => Op::Seti,
        "gtrr" => Op::Gtrr,
        "eqrr" => Op::Eqrr,
        other => panic!("unknown opcode {:?}", other),
    }
}

/// Parses `#ip N` plus three-operand instruction lines using opcode names.
fn parse(input: &str) -> Prog {
    let mut ip_reg = None;
    let mut ins = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(rest) = line.strip_prefix("#ip") {
            assert!(ip_reg.is_none(), "multiple #ip declarations");
            ip_reg = Some(rest.trim().parse::<usize>().expect("ip register"));
            continue;
        }
        let mut f = line.split_whitespace();
        let op = parse_op(f.next().expect("opcode"));
        let a: i64 = f.next().expect("operand a").parse().expect("a");
        let b: i64 = f.next().expect("operand b").parse().expect("b");
        let c: usize = f.next().expect("operand c").parse().expect("c");
        assert!(f.next().is_none(), "extra operands in {:?}", line);
        assert!(c < 6, "register out of range in {:?}", line);
        ins.push(Ins { op, a, b, c });
    }
    Prog {
        ip_reg: ip_reg.expect("#ip declaration missing"),
        ins,
    }
}

struct Outcome {
    regs: [i64; 6],
    steps: u64,
    /// Instruction-pointer values at the start of each executed instruction
    /// (only filled when tracing).
    #[allow(dead_code)]
    ips: Vec<i64>,
}

/// Safety valve so a misread of the halt rule surfaces as a panic instead of
/// a hung session.
const MAX_STEPS: u64 = 500_000_000;

/// Runs the program from `start` until the ip points outside the program.
/// Per the statement: just before each instruction the ip is written into the
/// bound register; just after, the bound register is written back to the ip;
/// then the ip is incremented by one.
///
/// With `early` set, the run stops as soon as instruction 1 is reached —
/// the handover point where the setup passes end and the main accumulation
/// loop begins (instruction 1 resets the loop counters). This keeps Part B
/// computable without stepping through its quadratic body; it assumes the
/// ip visits instruction 1 exactly once per run, which holds for this input.
fn run(prog: &Prog, start: [i64; 6], trace: bool, early: bool) -> Outcome {
    let mut regs = start;
    let mut ip: i64 = 0;
    let mut steps = 0u64;
    let mut ips = Vec::new();
    loop {
        if ip < 0 || ip >= prog.ins.len() as i64 {
            break; // loading outside the program halts immediately
        }
        if trace {
            ips.push(ip);
        }
        if early && ip == 1 {
            break;
        }
        regs[prog.ip_reg] = ip;
        let ins = prog.ins[ip as usize];
        match ins.op {
            Op::Addr => regs[ins.c] = regs[ins.a as usize] + regs[ins.b as usize],
            Op::Addi => regs[ins.c] = regs[ins.a as usize] + ins.b,
            Op::Mulr => regs[ins.c] = regs[ins.a as usize] * regs[ins.b as usize],
            Op::Muli => regs[ins.c] = regs[ins.a as usize] * ins.b,
            Op::Setr => regs[ins.c] = regs[ins.a as usize],
            Op::Seti => regs[ins.c] = ins.a,
            Op::Gtrr => {
                regs[ins.c] = if regs[ins.a as usize] > regs[ins.b as usize] {
                    1
                } else {
                    0
                }
            }
            Op::Eqrr => {
                regs[ins.c] = if regs[ins.a as usize] == regs[ins.b as usize] {
                    1
                } else {
                    0
                }
            }
        }
        ip = regs[prog.ip_reg] + 1;
        steps += 1;
        assert!(steps <= MAX_STEPS, "program did not halt");
    }
    Outcome { regs, steps, ips }
}

/// Sum of divisors of `n`, via trial-division factorization.
fn sigma(n: i64) -> i64 {
    assert!(n > 0);
    let mut result: i64 = 1;
    let mut m = n;
    let mut p: i64 = 2;
    while p * p <= m {
        if m % p == 0 {
            let mut term = 1;
            let mut power = 1;
            while m % p == 0 {
                m /= p;
                power *= p;
                term += power;
            }
            result *= term;
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if m > 1 {
        result *= m + 1;
    }
    result
}

/// The accumulation loop adds `reg1` to `reg0` exactly when `reg1 * reg4`
/// equals `reg2` for some `reg4` in 1..=reg2 — i.e., once per divisor of
/// `reg2`. So the final register 0 is whatever it held when the loop started
/// plus the sum of divisors of `reg2` at that moment. This replaces stepping
/// through the loop's ~N^2 iterations for large N; `part_a_formula_matches_vm`
/// below pins the equivalence against the fully stepped Part A run.
fn value_after_loop(regs_at_loop_start: &[i64; 6]) -> i64 {
    regs_at_loop_start[0] + sigma(regs_at_loop_start[2])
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
    let input = load_input();
    let prog = parse(&input);
    let out = run(&prog, [0; 6], false, false);
    println!(
        "Part A (register 0 at halt, after {} steps): {}",
        out.steps, out.regs[0]
    );
    // Part Two restarts the same process with register 0 = 1. That value
    // only matters for the setup pass (it redirects one jump), after which
    // register 0 is zeroed again before the accumulation loop runs.
    let setup = run(&prog, [1, 0, 0, 0, 0, 0], false, true);
    println!(
        "Part B (register 0 started at 1): {} (loop entered with reg2 = {})",
        value_after_loop(&setup.regs),
        setup.regs[2]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's example program, transcribed from the live page.
    const EXAMPLE: &str = "#ip 0
seti 5 0 1
seti 6 0 2
addi 0 1 0
addr 1 2 3
setr 1 0 0
seti 8 0 4
seti 9 0 5";

    #[test]
    fn statement_example_trace_and_halt_state() {
        let prog = parse(EXAMPLE);
        assert_eq!(prog.ip_reg, 0);
        let out = run(&prog, [0; 6], true, false);
        // The statement's execution table pins exactly these ip values.
        assert_eq!(out.ips, vec![0, 1, 2, 4, 6]);
        assert_eq!(out.steps, 5);
        // Final state after the last traced instruction (seti 9 0 5).
        assert_eq!(out.regs, [6, 5, 6, 0, 0, 9]);
    }

    #[test]
    fn sigma_known_values() {
        assert_eq!(sigma(1), 1);
        assert_eq!(sigma(6), 12); // 1+2+3+6
        assert_eq!(sigma(28), 56); // perfect number
        assert_eq!(sigma(1018), 1530); // 1018 = 2 * 509, both prime
    }

    /// The closed-form loop value must equal the fully stepped run on the
    /// real Part A input — the acceptance-verified anchor for the shortcut.
    #[test]
    fn part_a_formula_matches_vm() {
        let input = load_input();
        let prog = parse(&input);
        let full = run(&prog, [0; 6], false, false);
        let setup = run(&prog, [0; 6], false, true);
        assert_eq!(value_after_loop(&setup.regs), full.regs[0]);
        assert_eq!(full.regs[0], 1530);
        assert_eq!(setup.regs[2], 1018);
    }

    #[test]
    fn real_input_shape() {
        let input = load_input();
        let prog = parse(&input);
        assert_eq!(prog.ip_reg, 3);
        assert_eq!(prog.ins.len(), 36);
        for ins in &prog.ins {
            assert!(ins.c < 6);
        }
    }
}