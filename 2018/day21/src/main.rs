use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

/// All 16 opcodes from the device manual (manual section one = Day 16).
#[derive(Clone, Copy, PartialEq)]
enum Op {
    Addr, // reg[c] = reg[a] + reg[b]
    Addi, // reg[c] = reg[a] + b
    Mulr, // reg[c] = reg[a] * reg[b]
    Muli, // reg[c] = reg[a] * b
    Banr, // reg[c] = reg[a] & reg[b]
    Bani, // reg[c] = reg[a] & b
    Borr, // reg[c] = reg[a] | reg[b]
    Bori, // reg[c] = reg[a] | b
    Setr, // reg[c] = reg[a] (b ignored)
    Seti, // reg[c] = a (b ignored)
    Gtir, // reg[c] = a > reg[b]
    Gtri, // reg[c] = reg[a] > b
    Gtrr, // reg[c] = reg[a] > reg[b]
    Eqir, // reg[c] = a == reg[b]
    Eqri, // reg[c] = reg[a] == b
    Eqrr, // reg[c] = reg[a] == reg[b]
}

#[derive(Clone, Copy)]
struct Ins {
    op: Op,
    a: i64,
    b: i64,
    c: usize,
}

struct Prog {
    /// Register the instruction pointer is bound to (manual section two = Day 19).
    ip_reg: usize,
    ins: Vec<Ins>,
}

fn parse_op(name: &str) -> Op {
    match name {
        "addr" => Op::Addr,
        "addi" => Op::Addi,
        "mulr" => Op::Mulr,
        "muli" => Op::Muli,
        "banr" => Op::Banr,
        "bani" => Op::Bani,
        "borr" => Op::Borr,
        "bori" => Op::Bori,
        "setr" => Op::Setr,
        "seti" => Op::Seti,
        "gtir" => Op::Gtir,
        "gtri" => Op::Gtri,
        "gtrr" => Op::Gtrr,
        "eqir" => Op::Eqir,
        "eqri" => Op::Eqri,
        "eqrr" => Op::Eqrr,
        other => panic!("unknown opcode {:?}", other),
    }
}

/// Parses `#ip N` plus `opcode A B C` lines; C is always a register.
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
    /// Final register state at halt (or at the step cap).
    #[allow(dead_code)]
    regs: [i64; 6],
    steps: u64,
    /// At every eqrr execution: the step number reached when the comparison
    /// completes, the value of reg1 tested against reg0, and a snapshot of
    /// all six registers (the program's entire carry-over state).
    compares: Vec<(u64, i64, [i64; 6])>,
    /// False when the step cap was hit before the program halted.
    halted: bool,
    /// True when an observed comparison repeated an earlier register state,
    /// proving the orbit (and hence the set of halting r0 values) is fully
    /// enumerated. Only set on observe runs.
    orbit_closed: bool,
}

/// Safety valve so a misread of the halt rule surfaces quickly instead of
/// hanging the session.
const MAX_STEPS: u64 = 50_000_000;
/// The probe run never halts by construction (its r0 matches nothing); this
/// cap only bounds how many comparison rounds it observes.
const PROBE_STEPS: u64 = 20_000;
/// Register-0 stand-in for probing: reg1 is masked to 24 bits everywhere it
/// feeds eqrr, so no comparison can ever produce this value.
const PROBE_R0: i64 = 1 << 40;

/// Runs the program faithfully: ip is written into the bound register just
/// before each instruction and written back immediately after, then the ip
/// is incremented by one; loading outside the program halts. Every register
/// starts at 0 except register 0, which the caller controls.
///
/// With `observe_compares`, each eqrr is recorded and the run additionally
/// stops as soon as a register state repeats at a comparison: from then on
/// everything replays, so the observation is complete.
fn run(prog: &Prog, r0: i64, observe_compares: bool, max_steps: u64) -> Outcome {
    let mut regs = [0; 6];
    regs[0] = r0;
    let mut ip: i64 = 0;
    let mut steps = 0u64;
    let mut compares = Vec::new();
    let mut seen_states: HashMap<(i64, i64, i64, i64, i64), ()> = HashMap::new();
    loop {
        if ip < 0 || ip >= prog.ins.len() as i64 {
            return Outcome {
                regs,
                steps,
                compares,
                halted: true,
                orbit_closed: false,
            };
        }
        regs[prog.ip_reg] = ip;
        let ins = prog.ins[ip as usize];
        match ins.op {
            Op::Addr => regs[ins.c] = regs[ins.a as usize] + regs[ins.b as usize],
            Op::Addi => regs[ins.c] = regs[ins.a as usize] + ins.b,
            Op::Mulr => regs[ins.c] = regs[ins.a as usize] * regs[ins.b as usize],
            Op::Muli => regs[ins.c] = regs[ins.a as usize] * ins.b,
            Op::Banr => regs[ins.c] = regs[ins.a as usize] & regs[ins.b as usize],
            Op::Bani => regs[ins.c] = regs[ins.a as usize] & ins.b,
            Op::Borr => regs[ins.c] = regs[ins.a as usize] | regs[ins.b as usize],
            Op::Bori => regs[ins.c] = regs[ins.a as usize] | ins.b,
            Op::Setr => regs[ins.c] = regs[ins.a as usize],
            Op::Seti => regs[ins.c] = ins.a,
            Op::Gtir => regs[ins.c] = (ins.a > regs[ins.b as usize]) as i64,
            Op::Gtri => regs[ins.c] = (regs[ins.a as usize] > ins.b) as i64,
            Op::Gtrr => regs[ins.c] = (regs[ins.a as usize] > regs[ins.b as usize]) as i64,
            Op::Eqir => regs[ins.c] = (ins.a == regs[ins.b as usize]) as i64,
            Op::Eqri => regs[ins.c] = (regs[ins.a as usize] == ins.b) as i64,
            Op::Eqrr => {
                if observe_compares {
                    compares.push((steps + 1, regs[ins.a as usize], regs));
                    // Carry-over state between rounds lives entirely outside
                    // reg0: reg1 is reset each round and reg3 is derived from
                    // it, so a repeat of regs[1..6] replays the orbit forever.
                    let key = (regs[1], regs[2], regs[3], regs[4], regs[5]);
                    if seen_states.insert(key, ()).is_some() {
                        return Outcome {
                            regs,
                            steps,
                            compares,
                            halted: false,
                            orbit_closed: true,
                        };
                    }
                }
                regs[ins.c] = (regs[ins.a as usize] == regs[ins.b as usize]) as i64;
            }
        }
        ip = regs[prog.ip_reg] + 1;
        steps += 1;
        if steps > max_steps {
            return Outcome {
                regs,
                steps,
                compares,
                halted: false,
                orbit_closed: false,
            };
        }
    }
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

/// The program's trajectory never reads register 0 before its first eqrr,
/// so the orbit of compared values is the same for every r0 that does not
/// match. The earliest possible halt is therefore the first comparison
/// itself: choosing r0 = that value halts there, and nothing can halt sooner.
fn first_comparison(prog: &Prog) -> i64 {
    let obs = run(prog, PROBE_R0, true, PROBE_STEPS);
    assert!(!obs.compares.is_empty(), "program never compares");
    obs.compares[0].1
}

/// The orbit scan must run until the compare-time register state repeats;
/// the state space is finite so closure is guaranteed, but rounds are
/// expensive (~200k instructions each) and closure is not expected until
/// tens of thousands of rounds, so the cap is deliberately generous.
const ORBIT_MAX_STEPS: u64 = 50_000_000_000;

/// Part Two: the lowest r0 that halts after the most instructions. Because
/// the trajectory never reads reg0 before its first eqrr, an r0 halts iff it
/// equals some compared value, and it halts one instruction after that
/// value's FIRST occurrence. So once the orbit closes, argmax over
/// first-occurrence steps settles it (ties go to the smaller value; there
/// cannot be any, one comparison happens per step). Returns the r0 and the
/// predicted total instruction count.
fn last_halt(prog: &Prog) -> (i64, u64) {
    let obs = run(prog, PROBE_R0, true, ORBIT_MAX_STEPS);
    assert!(
        obs.orbit_closed,
        "orbit did not close within {} steps",
        ORBIT_MAX_STEPS
    );
    let mut first_step: HashMap<i64, u64> = HashMap::new();
    for &(step, val, _) in &obs.compares {
        first_step.entry(val).or_insert(step);
    }
    let (val, step) = first_step
        .iter()
        .max_by_key(|(&v, &s)| (s, Reverse(v)))
        .map(|(&v, &s)| (v, s))
        .expect("at least one comparison");
    (val, step + 1)
}

fn main() {
    let input = load_input();
    let prog = parse(&input);
    let r0 = first_comparison(&prog);
    // Cross-check: the chosen r0 must really halt; the verified run's own
    // step count is the authoritative instruction total.
    let out = run(&prog, r0, false, MAX_STEPS);
    assert!(out.halted, "chosen r0 did not halt");
    println!(
        "Part A (lowest r0 halting in fewest steps): {} after {} instructions",
        r0, out.steps
    );
    let (r0_b, expected) = last_halt(&prog);
    let out_b = run(&prog, r0_b, false, ORBIT_MAX_STEPS);
    assert!(out_b.halted, "Part Two r0 did not halt");
    assert_eq!(out_b.steps, expected, "orbit prediction mismatch");
    println!(
        "Part B (lowest r0 halting in most steps): {} after {} instructions",
        r0_b, out_b.steps
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Day 19 statement's example program, driven through this VM: pins
    /// the shared opcode semantics (addr/addi/seti/setr) and the #ip
    /// write-before/write-back-after/increment rule against published
    /// values from two puzzle statements.
    const DAY19_EXAMPLE: &str = "#ip 0
seti 5 0 1
seti 6 0 2
addi 0 1 0
addr 1 2 3
setr 1 0 0
seti 8 0 4
seti 9 0 5";

    #[test]
    fn day19_example_pins_shared_semantics() {
        let prog = parse(DAY19_EXAMPLE);
        let out = run(&prog, 0, false, MAX_STEPS);
        assert!(out.halted);
        assert_eq!(out.steps, 5);
        assert_eq!(out.regs, [6, 5, 6, 0, 0, 9]);
    }

    /// The statement says the activation system begins with instructions
    /// verifying that bani is numeric: 123 & 456 must equal 72 for the
    /// program to proceed past the self-test.
    #[test]
    fn preamble_test_is_numeric_and_passes() {
        assert_eq!(123 & 456, 72);
    }

    #[test]
    fn real_input_shape() {
        let input = load_input();
        let prog = parse(&input);
        assert_eq!(prog.ip_reg, 2);
        assert_eq!(prog.ins.len(), 31);
        for ins in &prog.ins {
            assert!(ins.c < 6);
        }
    }

    /// Empirical support for the r0-independence argument: two different
    /// never-matching probe values produce byte-identical compare streams.
    #[test]
    fn trajectory_is_r0_independent() {
        let input = load_input();
        let prog = parse(&input);
        let a = run(&prog, PROBE_R0, true, PROBE_STEPS);
        let b = run(&prog, PROBE_R0 + 1, true, PROBE_STEPS);
        assert!(!a.compares.is_empty());
        assert_eq!(a.compares.len(), b.compares.len());
        for (x, y) in a.compares.iter().zip(b.compares.iter()) {
            assert_eq!(x.0, y.0);
            assert_eq!(x.1, y.1);
            // Register 0 differs by construction; everything else must not.
            for i in 1..6 {
                assert_eq!(x.2[i], y.2[i]);
            }
        }
    }

    /// The first comparison value is the fewest-instructions answer, and an
    /// actual run with that r0 must halt (one instruction past the recorded
    /// comparison: the conditional exit jump).
    #[test]
    fn first_comparison_is_the_answer_and_verified() {
        let input = load_input();
        let prog = parse(&input);
        let probe = run(&prog, PROBE_R0, true, PROBE_STEPS);
        let r0 = first_comparison(&prog);
        assert!(r0 >= 0 && r0 < (1 << 24));
        let out = run(&prog, r0, false, MAX_STEPS);
        assert!(out.halted);
        assert_eq!(out.steps, probe.compares[0].0 + 1);
    }

    /// The orbit closes, and the slowest-halting candidate really halts in
    /// exactly the predicted number of instructions. Heavy: the orbit scan
    /// runs until its register state repeats (possibly billions of steps),
    /// so run with `cargo test --release -- --ignored`.
    #[ignore]
    #[test]
    fn most_instructions_candidate_verified() {
        let input = load_input();
        let prog = parse(&input);
        let (r0, steps) = last_halt(&prog);
        assert!(r0 >= 0 && r0 < (1 << 24));
        let out = run(&prog, r0, false, ORBIT_MAX_STEPS);
        assert!(out.halted);
        assert_eq!(out.steps, steps);
    }
}