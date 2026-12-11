use std::env;
use std::fs;
use std::path::PathBuf;

fn load_input() -> String {
    for base in [
        PathBuf::from("."),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    ] {
        let p = base.join("input.txt");
        if let Ok(s) = fs::read_to_string(&p) {
            return s;
        }
    }
    eprintln!("could not find input.txt");
    std::process::exit(1);
}

/// One parsed instruction. Register operands are indices 0..8 ('a'..'h');
/// `Imm` carries a signed integer literal. Jump offsets may be either form.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Op {
    Set { dst: u8, src: Operand },
    Sub { dst: u8, src: Operand },
    Mul { dst: u8, src: Operand },
    Jnz { cond: Operand, off: Operand },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operand {
    Reg(u8),
    Imm(i64),
}

/// Parse the coprocessor listing. Framing blank lines are dropped; an
/// interior blank line, an unknown opcode, a wrong-case or multi-character
/// register, a malformed literal, a numeric target on any of the three
/// register-writing ops, or a wrong arity yields `None`.
fn parse(input: &str) -> Option<Vec<Op>> {
    let all: Vec<&str> = input.lines().collect();
    let first = all.iter().position(|l| !l.trim().is_empty())?;
    let last = all.iter().rposition(|l| !l.trim().is_empty())?;
    let mut prog = Vec::new();
    for line in &all[first..=last] {
        let line = line.trim();
        if line.is_empty() {
            return None; // interior blank
        }
        let toks: Vec<&str> = line.split_whitespace().collect();
        if !(2..=3).contains(&toks.len()) {
            return None;
        }
        let op = match toks[0] {
            "set" | "sub" | "mul" | "jnz" => toks[0],
            _ => return None,
        };
        let reg = |t: &str| -> Option<u8> {
            let mut cs = t.chars();
            let c = cs.next()?;
            if cs.next().is_some() || !('a'..='h').contains(&c) {
                return None;
            }
            Some(c as u8 - b'a')
        };
        let imm = |t: &str| -> Option<i64> {
            if t.is_empty() {
                return None;
            }
            let (neg, digits) = match t.as_bytes()[0] {
                b'-' => (true, &t[1..]),
                b'+' => (false, &t[1..]),
                _ => (false, t),
            };
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let mut v: i64 = digits.parse().ok()?;
            if neg {
                v = -v;
            }
            Some(v)
        };
        let operand = |t: &str| -> Option<Operand> {
            if let Some(r) = reg(t) {
                Some(Operand::Reg(r))
            } else {
                imm(t).map(Operand::Imm)
            }
        };
        prog.push(match (op, toks.len()) {
            ("set" | "sub" | "mul", 3) => {
                let dst = reg(toks[1])?; // writing ops need a real register
                let src = operand(toks[2])?;
                match op {
                    "set" => Op::Set { dst, src },
                    "sub" => Op::Sub { dst, src },
                    _ => Op::Mul { dst, src },
                }
            }
            ("jnz", 3) => {
                let cond = operand(toks[1])?;
                let off = operand(toks[2])?;
                Op::Jnz { cond, off }
            }
            _ => return None, // wrong arity for this opcode
        });
    }
    if prog.is_empty() {
        return None;
    }
    Some(prog)
}

/// Outcome of a faithful run: final register bank and how many `mul`
/// executed. A `None` from `run` means the step cap was tripped (the program
/// never halted); `Some` means the pointer walked off the end of the listing.
#[derive(Clone, Copy, Debug)]
struct RunResult {
    pub regs: [i64; 8],
    pub muls: u64,
}

const B: usize = 1; // index of register 'b'
const C: usize = 2; // index of register 'c'
#[allow(dead_code)] // referenced only from #[cfg(test)] helpers below
const F: usize = 5; // index of register 'f'
#[allow(dead_code)] // referenced only from #[cfg(test)] helpers below
const H: usize = 7; // index of register 'h'

/// Run `prog` from `init` until the instruction pointer leaves the listing.
/// Offsets are relative to the CURRENT instruction ("+2 skips the next",
/// "-1 revisits the previous"). Returns `None` if `step_cap` is exceeded
/// (only reachable for programs that genuinely never halt).
fn run(prog: &[Op], init: [i64; 8], step_cap: u64) -> Option<RunResult> {
    let mut r = init;
    let read = |o: &Operand, r: &[i64; 8]| -> i64 {
        match o {
            Operand::Reg(i) => r[*i as usize],
            Operand::Imm(v) => *v,
        }
    };
    let mut pc: i64 = 0;
    let mut muls = 0u64;
    let mut steps = 0u64;
    while pc >= 0 && (pc as usize) < prog.len() {
        steps += 1;
        if steps > step_cap {
            return None;
        }
        match &prog[pc as usize] {
            Op::Set { dst, src } => r[*dst as usize] = read(src, &r),
            Op::Sub { dst, src } => r[*dst as usize] -= read(src, &r),
            Op::Mul { dst, src } => {
                r[*dst as usize] *= read(src, &r);
                muls += 1;
            }
            Op::Jnz { cond, off } => {
                if read(cond, &r) != 0 {
                    pc += read(off, &r);
                    continue;
                }
            }
        }
        pc += 1;
    }
    Some(RunResult { regs: r, muls })
}

/// Part One: run the served listing from the zeroed register bank (debug
/// mode, a=0) and count `mul` invocations.
pub fn part_one(input: &str) -> Option<u64> {
    let prog = parse(input)?;
    run(&prog, [0; 8], 50_000_000).map(|r| r.muls)
}

/// Faithfully execute the PROLOGUE (the first eight instructions) with a=1,
/// which is exactly the arithmetic the statement describes: b = 93*100 +
/// 100000 and c = b + 17000. Running the fragment to completion (the ninth
/// instruction would fall off the truncated listing) hands back the precise
/// starting values without touching the quadratic main loop.
pub fn prologue_bc(input: &str) -> Option<(i64, i64)> {
    let prog = parse(input)?;
    if prog.len() < 8 {
        return None;
    }
    let mut init = [0i64; 8];
    init[0] = 1; // flip the debug switch: register a = 1
    let res = run(&prog[..8], init, 1_000)?;
    Some((res.regs[B], res.regs[C]))
}

/// True when `n` (> 1) has a divisor other than 1 and itself. Trial division
/// up to sqrt(n): the progression tops out near 1.3e5, so sqrt is ~360.
fn is_composite(n: i64) -> bool {
    if n < 4 {
        return n >= 4 && false; // 0..3 are neither prime nor composite here
    }
    let mut d = 2i64;
    while d * d <= n {
        if n % d == 0 {
            return true;
        }
        d += 1;
    }
    false
}

/// Part Two, optimized. With a=1 the program:
///   1. sets b=109300, c=126300 via the prologue (recovered faithfully),
///   2. for each b, the nested d/e loops set f=0 exactly when b is COMPOSITE
///      (they scan every ordered pair d,e in [2,b-1] for d*e==b),
///   3. `sub h -1` (=> h += 1) runs only when f==0, i.e. only for composite
///      b, and
///   4. the outer loop adds 17 to b each pass and halts once b == c.
/// So the final h is simply the number of composite terms in the arithmetic
/// progression b0, b0+17, ..., c. Simulating the quadratic inner loop would
/// be ~1e13 operations; this closed form is exact.
pub fn part_two(input: &str) -> Option<i64> {
    let (b0, c) = prologue_bc(input)?;
    const STEP: i64 = 17; // the `sub b -17` in the outer loop
    if c <= b0 || (c - b0) % STEP != 0 {
        return None; // progression would never land exactly on c
    }
    let mut h = 0i64;
    let mut b = b0;
    while b <= c {
        if is_composite(b) {
            h += 1;
        }
        b += STEP;
    }
    Some(h)
}

fn main() {
    let txt = load_input();
    match part_one(&txt) {
        Some(n) => println!("Part A (mul invocations) : {n}"),
        None => eprintln!("Part A: could not parse the program"),
    }
    match part_two(&txt) {
        Some(n) => println!("Part B (final value of register h with a=1) : {n}"),
        None => eprintln!("Part B: could not solve the program"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Offset convention pinned from the statement parenthetical: "+2 skips
    /// the next instruction" (lands two ahead), "-1 revisits the previous".
    #[test]
    fn jump_offsets_are_current_relative() {
        let p = parse("set a 1\njnz a 2\nmul b 9").unwrap();
        assert_eq!(run(&p, [0; 8], 1000).unwrap().muls, 0);
        let p = parse("set a 1\nsub a 1\njnz a -2\nmul b 5").unwrap();
        assert_eq!(run(&p, [0; 8], 1000).unwrap().muls, 1);
        let p = parse("set c 2\nsub c 1\njnz c -1\nmul b 5").unwrap();
        assert_eq!(run(&p, [0; 8], 1000).unwrap().muls, 1);
    }

    /// Parser rejections: wrong case, multi-char/out-of-range registers,
    /// numeric write targets, bad literals, wrong arities, unknown opcodes.
    #[test]
    fn parser_rejects_bad_listings() {
        for bad in [
            "",
            "\n\n",
            "set a 1\n\nset b 2",
            "SET a 1",
            "set A 1",
            "set ab 1",
            "set i 1",
            "set a +1x",
            "set a 1 2",
            "set a",
            "set 1 2",
            "mul 3 2",
            "jnz 1",
            "jmp 1",
            "set a 1\nfrobnicate b 2",
        ] {
            assert_eq!(parse(bad), None, "should reject {bad:?}");
        }
        assert!(parse("\nset a 1\njnz a b\n").is_some());
    }

    /// THE key equivalence: the served nested d/e loop sets f=0 exactly when
    /// b is composite. The block is lifted VERBATIM from the served listing
    /// (indices 8..=23, "set f 1" .. "jnz g -13"), which reads register b and
    /// is self-contained (both back-edges land inside it). Checked against a
    /// trial-division reference for every b in 3..=300. (b=2 is skipped: the
    /// loop's exit tests `e==b` only after incrementing e, so b=2 would spin —
    /// but b=2 never occurs in the real program.)
    #[test]
    fn inner_loop_is_exactly_a_composite_test() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        let lines: Vec<&str> = txt.lines().collect();
        let block = lines[8..24].join("\n"); // indices 8..=23 verbatim
        assert_eq!(lines[8], "set f 1");
        assert_eq!(lines[23], "jnz g -13");
        for b in 3..=300i64 {
            let p = parse(&block).unwrap();
            let mut init = [0i64; 8];
            init[B] = b;
            let f = run(&p, init, 20_000_000).unwrap().regs[F];
            assert_eq!(f == 0, is_composite(b), "b={b}: f={f}");
        }
    }

    /// End-to-end equivalence on a SMALL progression using the REAL main loop
    /// lifted verbatim from the served listing (lines 8..31), preloaded with
    /// b=11, c=96 (step 17 => terms 11,28,45,62,79,96; composites 28,45,62,96
    /// => h=4, primes 11,79 skipped). Faithful run must equal the closed form.
    #[test]
    fn closed_form_matches_faithful_small_run() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        let lines: Vec<&str> = txt.lines().collect();
        let main_loop = lines[8..].join("\n"); // indices 8..31 verbatim
        let toy = format!("set b 11\nset c 96\n{main_loop}");
        let p = parse(&toy).expect("toy parses");
        let mut init = [0i64; 8];
        init[B] = 11;
        init[C] = 96;
        let h = run(&p, init, 5_000_000).expect("toy halts").regs[H];
        // closed-form prediction for the same progression:
        let expect: i64 = (11..=96)
            .step_by(17)
            .filter(|&b| is_composite(b))
            .count() as i64;
        assert_eq!(h, expect);
        assert_eq!(h, 4);
    }

    /// The prologue fragment, run faithfully with a=1, yields the exact
    /// starting b and c the statement describes.
    #[test]
    fn prologue_yields_starting_values() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        let (b0, c) = prologue_bc(&txt).expect("prologue runs");
        assert_eq!(b0, 109_300);
        assert_eq!(c, 126_300);
        assert_eq!((c - b0) % 17, 0, "progression lands exactly on c");
    }

    /// Served listing shape anchors.
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 280, "exact byte length");
        let lines: Vec<&str> = txt.lines().collect();
        assert_eq!(lines.len(), 32, "32 instructions");
        assert_eq!(lines[0], "set b 93");
        assert_eq!(lines[31], "jnz 1 -23");
        assert!(parse(&txt).is_some(), "served program parses");
    }

    /// Part-One anchor: one main-loop pass over b=93, d,e in 2..=92 => 91*91.
    #[test]
    fn real_input_part_one() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_one(&txt), Some(8281));
    }

    /// Part-Two anchor: composites among 109300+17k, k=0..1000 (cross-checked
    /// against an independent sieve: 911 composite, 90 prime).
    #[test]
    fn real_input_part_two() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_two(&txt), Some(911));
    }
}