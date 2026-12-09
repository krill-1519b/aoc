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

/// One operand of a Duet instruction: either a single-letter register name
/// or an integer literal. Pinned wording: "Many of the instructions can take
/// either a register (a single letter) or a number."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arg {
    /// A register named by one ASCII lowercase letter.
    Reg(char),
    /// An integer literal (an optional minus sign followed by digits).
    Num(i64),
}

/// The seven determined instructions. Their names are pinned verbatim from
/// the live page ("snd", "set", "add", "mul", "mod", "rcv", "jgz").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Snd,
    Set,
    Add,
    Mul,
    Mod,
    Rcv,
    Jgz,
}

/// One parsed instruction: opcode plus its operands (`snd`/`rcv` carry one,
/// the other five carry two).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instr {
    op: Op,
    x: Arg,
    y: Option<Arg>,
}

/// Parse one operand token. Register form is exactly one ASCII lowercase
/// letter; number form is an optional leading minus and at least one digit
/// (no sign padding, no empty fields, overflow rejected).
fn parse_arg(tok: &str) -> Option<Arg> {
    if tok.len() == 1 && tok.as_bytes()[0].is_ascii_lowercase() {
        return Some(Arg::Reg(tok.as_bytes()[0] as char));
    }
    let (sign, digits) = match tok.strip_prefix('-') {
        Some(d) => (-1i64, d),
        None => (1, tok),
    };
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    // Parse the magnitude wide so negative literals down to i64::MIN are
    // representable, then check the signed fit.
    let mag: i128 = digits.parse().ok()?;
    let n = i128::from(sign) * mag;
    if n < i128::from(i64::MIN) || n > i128::from(i64::MAX) {
        return None;
    }
    Some(Arg::Num(n as i64))
}

/// Parse a full Duet program. Framing whitespace around lines is tolerated
/// but any interior blank line, wrong operand count, unknown opcode casing
/// or junk token yields `None`. The program must be non-empty.
pub fn parse_duet(input: &str) -> Option<Vec<Instr>> {
    let lines: Vec<&str> = input.lines().map(|l| l.trim()).collect();
    // Drop framing blank lines only; an interior gap breaks the listing.
    let first = lines.iter().position(|l| !l.is_empty())?;
    let last = lines.iter().rposition(|l| !l.is_empty())?;
    if lines[first..=last].iter().any(|l| l.is_empty()) {
        return None;
    }
    let mut out = Vec::new();
    for body in &lines[first..=last] {
        let toks: Vec<&str> = body.split_whitespace().collect();
        let (op, arity) = match *toks.first()? {
            "snd" => (Op::Snd, 1),
            "set" => (Op::Set, 2),
            "add" => (Op::Add, 2),
            "mul" => (Op::Mul, 2),
            "mod" => (Op::Mod, 2),
            "rcv" => (Op::Rcv, 1),
            "jgz" => (Op::Jgz, 2),
            _ => return None,
        };
        if toks.len() != arity + 1 {
            return None;
        }
        let x = parse_arg(toks[1])?;
        let y = match toks.get(2) {
            Some(tok) => Some(parse_arg(tok)?),
            None => None,
        };
        // The five two-operand register instructions write into register
        // X ("sets register X ...", "increases register X by ..."), so a
        // literal target is not a program instruction at all. (`snd`,
        // `rcv`, and `jgz` happily take bare numbers — the real input even
        // contains "jgz 1 3".)
        if matches!(x, Arg::Num(_)) && !matches!(op, Op::Snd | Op::Rcv | Op::Jgz) {
            return None;
        }
        out.push(Instr { op, x, y });
    }
    Some(out)
}

/// Registers: "each named with a single letter", values are ordinary
/// integers (unbounded for our purposes), and "each register should start
/// with a value of 0". Missing registers read as zero.
type Regs = std::collections::HashMap<char, i128>;

/// Resolve an operand against the register table.
fn val(regs: &Regs, a: Arg) -> i128 {
    match a {
        Arg::Reg(c) => regs.get(&c).copied().unwrap_or(0),
        Arg::Num(n) => n as i128,
    }
}

/// The Duet machine between steps. `pc` points at the next instruction; a
/// jump off either end leaves the valid range and terminates the program
/// ("Continuing (or jumping) off either end of the program terminates
/// it.").
pub struct Duet {
    prog: Vec<Instr>,
    pub pc: usize,
    pub regs: Regs,
    /// Frequency of the most recently played sound, if any has been yet
    /// ("the frequency of the last sound played").
    pub last_sound: Option<i128>,
    /// True once an `rcv` recovered while its register was non-zero.
    pub recovered: bool,
}

impl Duet {
    pub fn new(prog: Vec<Instr>) -> Self {
        Self {
            prog,
            pc: 0,
            regs: Regs::new(),
            last_sound: None,
            recovered: false,
        }
    }

    /// Perform the instruction at `pc`, execute it, and advance the
    /// program counter ("After any other instruction, the program
    /// continues with the next instruction"; a qualifying `jgz` moves by
    /// its offset instead). Returns true for every call that executed an
    /// instruction — even the one that leaves the program — and false only
    /// when called while execution has already terminated.
    pub fn step(&mut self) -> bool {
        let pc = self.pc;
        if pc >= self.prog.len() {
            return false;
        }
        // Extract the instruction by value (it is Copy) so the mutable
        // register updates below do not fight a lingering borrow.
        let Instr { op, x, y } = self.prog[pc];
        let jump = match (op, x, y) {
            (Op::Snd, x, _) => {
                self.last_sound = Some(val(&self.regs, x));
                None
            }
            (Op::Set, Arg::Reg(x), Some(y)) => {
                self.regs.insert(x, val(&self.regs, y));
                None
            }
            (Op::Add, Arg::Reg(x), Some(y)) => {
                self.regs.insert(
                    x,
                    val(&self.regs, Arg::Reg(x)) + val(&self.regs, y),
                );
                None
            }
            (Op::Mul, Arg::Reg(x), Some(y)) => {
                self.regs.insert(
                    x,
                    val(&self.regs, Arg::Reg(x)) * val(&self.regs, y),
                );
                None
            }
            (Op::Mod, Arg::Reg(x), Some(y)) => {
                self.regs.insert(
                    x,
                    val(&self.regs, Arg::Reg(x)).rem_euclid(val(&self.regs, y)),
                );
                None
            }
            (Op::Rcv, x, _) => {
                if val(&self.regs, x) != 0 {
                    self.recovered = true;
                }
                None
            }
            (Op::Jgz, x, Some(y)) => {
                if val(&self.regs, x) > 0 {
                    Some(val(&self.regs, y))
                } else {
                    None
                }
            }
            _ => unreachable!("parser enforces operand shape"),
        };
        // Wide arithmetic so a huge offset cannot even overflow the
        // counter; landing outside [0, len) ends the program (a sentinel
        // keeps later calls false), but this call DID execute an
        // instruction, so it still reports success.
        let wide = pc as i128 + match jump {
            Some(off) => off,
            None => 1,
        };
        self.pc = if (0..self.prog.len() as i128).contains(&wide) {
            wide as usize
        } else {
            self.prog.len()
        };
        true
    }

    /// Run until the program terminates. Terminated programs recover at
    /// most once: we stop stepping the moment a recovery happens.
    pub fn run(&mut self) {
        loop {
            if self.recovered {
                break;
            }
            if !self.step() {
                break;
            }
        }
    }
}

/// Part One: "What is the value of the recovered frequency (the value of
/// the most recently played sound) the first time a rcv instruction is
/// executed with a non-zero value?"
pub fn part_one(input: &str) -> Option<i128> {
    let prog = parse_duet(input)?;
    let mut m = Duet::new(prog);
    m.run();
    if !m.recovered {
        return None;
    }
    m.last_sound
}

/// The Part-Two setup: the SAME program running twice at once. Each copy
/// gets its own registers (all zero except `p`, which begins with the
/// program ID — "one 0 and the other 1") and its own FIFO message queue.
/// `snd X` appends the value of X to the OTHER copy's queue (a copy never
/// receives what it sent), `rcv X` removes the queue head into register X
/// or WAITS with no state change when the queue is empty, and the pair
/// terminates when neither copy can act anymore ("both programs reach a
/// deadlock. When this happens, both programs terminate" — falling off
/// either end likewise ends a copy).
pub struct Duo {
    prog: Vec<Instr>,
    regs: [Regs; 2],
    pc: [usize; 2],
    queue: [std::collections::VecDeque<i128>; 2],
    /// How many times each copy has executed `snd`.
    pub sends: [u64; 2],
}

impl Duo {
    pub fn new(prog: Vec<Instr>) -> Self {
        let mut r0 = Regs::new();
        r0.insert('p', 0);
        let mut r1 = Regs::new();
        r1.insert('p', 1);
        Self {
            prog,
            regs: [r0, r1],
            pc: [0, 0],
            queue: [
                std::collections::VecDeque::new(),
                std::collections::VecDeque::new(),
            ],
            sends: [0, 0],
        }
    }

    /// Whether copy `pid` could execute its next instruction right now: it
    /// must still be inside the listing, and a pending `rcv` needs a
    /// non-empty queue to do anything at all.
    pub fn can_act(&self, pid: usize) -> bool {
        let code = self.pc[pid];
        if code >= self.prog.len() {
            return false;
        }
        if self.prog[code].op == Op::Rcv {
            return !self.queue[pid].is_empty();
        }
        true
    }

    /// Execute exactly one instruction of copy `pid`. Call only when
    /// `can_act(pid)` holds; a starving `rcv` waits instead of executing.
    pub fn step(&mut self, pid: usize) {
        let Instr { op, x, y } = self.prog[self.pc[pid]];
        let jump = match (op, x, y) {
            (Op::Snd, v, _) => {
                self.queue[1 - pid].push_back(val(&self.regs[pid], v));
                self.sends[pid] += 1;
                None
            }
            (Op::Set, Arg::Reg(r), Some(v)) => {
                self.regs[pid].insert(r, val(&self.regs[pid], v));
                None
            }
            (Op::Add, Arg::Reg(r), Some(v)) => {
                self.regs[pid].insert(
                    r,
                    val(&self.regs[pid], Arg::Reg(r)) + val(&self.regs[pid], v),
                );
                None
            }
            (Op::Mul, Arg::Reg(r), Some(v)) => {
                self.regs[pid].insert(
                    r,
                    val(&self.regs[pid], Arg::Reg(r)) * val(&self.regs[pid], v),
                );
                None
            }
            (Op::Mod, Arg::Reg(r), Some(v)) => {
                self.regs[pid].insert(
                    r,
                    val(&self.regs[pid], Arg::Reg(r)).rem_euclid(val(&self.regs[pid], v)),
                );
                None
            }
            (Op::Rcv, Arg::Reg(r), _) => {
                let next = self.queue[pid].pop_front().expect("can_act precondition");
                self.regs[pid].insert(r, next);
                None
            }
            (Op::Jgz, v, Some(off)) => {
                // Offset when the value is greater than zero, otherwise
                // the natural +1 continuation.
                Some(if val(&self.regs[pid], v) > 0 {
                    val(&self.regs[pid], off)
                } else {
                    1
                })
            }
            _ => unreachable!("parser enforces operand shape"),
        };
        // Wide arithmetic: landing outside [0, len) ends that copy ("off
        // either end of the program terminates it").
        let wide = self.pc[pid] as i128 + jump.unwrap_or(1);
        self.pc[pid] = if (0..self.prog.len() as i128).contains(&wide) {
            wide as usize
        } else {
            self.prog.len()
        };
    }

    /// Alternate the two copies one instruction at a time (any fair pace
    /// works — "it would be equally valid for the programs to run at
    /// different speeds") until both have terminated.
    pub fn run(&mut self) {
        while self.can_act(0) || self.can_act(1) {
            for pid in [0usize, 1] {
                if self.can_act(pid) {
                    self.step(pid);
                }
            }
        }
    }
}

/// Part Two: "Once both of your programs have terminated (regardless of
/// what caused them to do so), how many times did program 1 send a value?"
pub fn part_two(input: &str) -> Option<u64> {
    let prog = parse_duet(input)?;
    let mut d = Duo::new(prog);
    d.run();
    Some(d.sends[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATEMENT_PROGRAM: &str = "\
set a 1
add a 2
mul a a
mod a 5
snd a
set a 0
rcv a
jgz a -1
set a 1
jgz a -2";

    /// Full walk of the statement example, every quoted figure pinned
    /// verbatim: "The first four instructions set a to 1, add 2 to it,
    /// square it, and then set it to itself modulo 5, resulting in a value
    /// of 4." ... "Then, a sound with frequency 4 (the value of a) is
    /// played." ... "a is set to 0, causing the subsequent rcv and jgz
    /// instructions to both be skipped" ... "jumping back two instructions
    /// to another jump, which jumps again to the rcv, which ultimately
    /// triggers the recover operation." ... "the frequency of the last
    /// sound played is 4."
    #[test]
    fn statement_example_walk() {
        let prog = parse_duet(STATEMENT_PROGRAM).expect("statement example parses");
        assert_eq!(prog.len(), 10);
        let mut m = Duet::new(prog);
        // First four instructions: 1 -> 3 -> 9 -> 4.
        for _ in 0..4 {
            assert!(m.step());
        }
        assert_eq!(m.regs.get(&'a').copied(), Some(4));
        // snd a plays frequency 4.
        assert!(m.step());
        assert_eq!(m.last_sound, Some(4));
        // set a 0.
        assert!(m.step());
        assert_eq!(m.regs.get(&'a').copied(), Some(0));
        // rcv a does nothing while a is 0 ...
        assert!(m.step());
        assert!(!m.recovered);
        // ... and jgz a -1 is skipped because a is not greater than 0, so
        // execution falls onto 'set a 1'.
        assert!(m.step());
        assert_eq!(m.pc, 8, "skipped jgz lands on 'set a 1'");
        // set a 1 re-arms the tail.
        assert!(m.step());
        assert_eq!(m.regs.get(&'a').copied(), Some(1));
        // jgz a -2 fires: "jumping back two instructions to another jump".
        assert!(m.step());
        assert_eq!(m.pc, 7, "lands on jgz a -1");
        // "... which jumps again to the rcv".
        assert!(m.step());
        assert_eq!(m.pc, 6, "jumps onto the rcv");
        // The rcv now recovers.
        assert!(m.step());
        assert!(m.recovered);
        assert_eq!(part_one(STATEMENT_PROGRAM), Some(4));
    }

    /// Instruction-by-instruction semantics pins.
    #[test]
    fn arithmetic_pins() {
        let prog = parse_duet("\
set a 7
mul a -3
add a 2
mod a 10
snd a")
        .expect("parses");
        let mut m = Duet::new(prog);
        m.run();
        // 7 * -3 = -21; -21 + 2 = -19; remainder of dividing -19 by 10 is
        // 1 (the quotient rounds toward negative infinity here).
        assert_eq!(m.last_sound, Some(1));
    }

    /// Jump offsets pin: "An offset of 2 skips the next instruction, an
    /// offset of -1 jumps to the previous instruction, and so on."
    #[test]
    fn jump_offsets_pin() {
        // Offset 2 skips exactly one instruction: the jump lands past
        // 'set a 0' onto the final 'snd a', which plays the UNzeroed a=5.
        // Without the skip the same program would end playing 0.
        let p = parse_duet("set a 5\nsnd 9\njgz a 2\nset a 0\nsnd a")
            .expect("parses");
        let mut m = Duet::new(p);
        m.run();
        assert_eq!(m.last_sound, Some(5), "skipping 'set a 0' leaves a at 5 for the final snd");

        // Offset -1 revisits the immediately previous instruction. Driving
        // the machine by hand shows the counter arriving back at index 1;
        // (continuing would loop forever, which is precisely the point.)
        let p = parse_duet("set a 5\nsnd 9\njgz a -1\nsnd a")
            .expect("parses");
        let mut m = Duet::new(p);
        assert!(m.step());
        assert!(m.step());
        assert_eq!(m.pc, 2, "fallen onto the jgz itself");
        assert!(m.step());
        assert_eq!(m.pc, 1, "the -1 offset stepped back over snd 9");
    }

    /// "Continuing (or jumping) off either end of the program terminates
    /// it." Forward: an ordinary fall-off after the final line, and an
    /// explicit forward jump past it. Backward: jumping before index 0.
    #[test]
    fn terminating_off_either_end() {
        let mut m = Duet::new(parse_duet("set a 1").unwrap());
        assert!(m.step());
        assert!(!m.step(), "falling off the far end terminates");

        let mut m = Duet::new(parse_duet("set a 5\njgz a 100").unwrap());
        m.run();
        assert!(!m.recovered, "a jump far past the end just terminates");

        let mut m = Duet::new(parse_duet("set a 5\njgz a -3").unwrap());
        m.run();
        assert!(!m.recovered, "a backward jump past the near end just terminates");
    }

    /// rcv is silent while its register is zero and stays inert across
    /// repeated visits.
    #[test]
    fn rcv_zero_is_noop() {
        let p = parse_duet("rcv a\nrcv a\nset a 1\nrcv a").unwrap();
        let mut m = Duet::new(p);
        m.run();
        assert!(m.recovered);
        assert_eq!(m.last_sound, None, "no sound was ever played");
    }

    /// Parser rejection matrix.
    #[test]
    fn parser_rejects_bad_programs() {
        for bad in [
            "",
            "   \n  ",       // only framing blanks, no program
            "set a 1\n\nadd b 2", // interior blank line
            "snd a 5",           // wrong operand count
            "set a",             // missing operand
            "set a 1 2",         // extra operand
            "SND a",             // wrong-case opcode
            "rec a",             // unknown opcode
            "set A 1",           // uppercase register
            "set aa 1",          // multi-character register
            "set 2x 1",          // junk operand
            "set a +3",          // plus-signed literal
            "set a -",           // dangling sign
            "set a --3",         // double sign
            "set a 123456789012345678901234", // i64 overflow
            "x y z",             // unknown opcode with operands
            "set 5 1",           // literal target on a register write
            "add 9 b",
            "mul 4 c",
            "mod 0 d",
        ] {
            assert_eq!(parse_duet(bad), None, "should reject {bad:?}");
        }
        // Accepted framing variants.
        assert_eq!(
            parse_duet("\n  snd a  \n\tset b -7\n\n"),
            Some(vec![
                Instr { op: Op::Snd, x: Arg::Reg('a'), y: None },
                Instr { op: Op::Set, x: Arg::Reg('b'), y: Some(Arg::Num(-7)) },
            ])
        );
        // Large-but-fitting literals.
        assert!(parse_duet("set a -9223372036854775808").is_some());
    }

    /// Real served input anchors: 352 raw bytes, 41 instructions, census
    /// per opcode, opening and closing lines pinned verbatim.
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 352);
        let prog = parse_duet(&txt).expect("parses");
        assert_eq!(prog.len(), 41);
        let mut count = [0u32; 7];
        for i in &prog {
            count[match i.op {
                Op::Snd => 0,
                Op::Set => 1,
                Op::Add => 2,
                Op::Mul => 3,
                Op::Mod => 4,
                Op::Rcv => 5,
                Op::Jgz => 6,
            }] += 1;
        }
        assert_eq!(count, [4, 10, 6, 5, 3, 3, 10]);
        assert_eq!(
            (&prog[0], &prog[40]),
            (
                &Instr { op: Op::Set, x: Arg::Reg('i'), y: Some(Arg::Num(31)) },
                &Instr { op: Op::Jgz, x: Arg::Reg('a'), y: Some(Arg::Num(-19)) }
            )
        );
    }

    /// End-to-end anchor, independently reproduced by a separate Node
    /// implementation over the same bytes (which also traces the full
    /// register state at the recovering rcv): the program runs through its
    /// first loop with `a` stuck at 1, plays b = 3423, recovers at the
    /// bottom of the loop.
    #[test]
    fn real_input_part_one() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_one(&txt), Some(3423));
    }

    const STATEMENT_DUO: &str = "snd 1\nsnd 2\nsnd p\nrcv a\nrcv b\nrcv c\nrcv d";

    /// Full pin of the Part-Two statement example, verbatim from the live
    /// page: "Both programs begin by sending three values to the other.
    /// Program 0 sends 1, 2, 0; program 1 sends 1, 2, 1. Then, each
    /// program receives a value (both 1) and stores it in a, receives
    /// another value (both 2) and stores it in b, and then each receives
    /// the program ID of the other program (program 0 receives 1; program
    /// 1 receives 0) and stores it in c. ... Finally, both programs try
    /// to rcv a fourth time, but no data is waiting for either of them,
    /// and they reach a deadlock."
    #[test]
    fn statement_duo_example() {
        let prog = parse_duet(STATEMENT_DUO).expect("statement duo parses");
        let mut d = Duo::new(prog);
        // "Both programs begin by sending three values": advance copy 0
        // through all of snd 1, snd 2, snd p.
        for _ in 0..3 {
            assert!(d.can_act(0));
            d.step(0);
        }
        assert_eq!(d.pc[0], 3, "sitting on 'rcv a'");
        assert!(!d.can_act(0), "stalled on first rcv until a message arrives");
        assert_eq!(d.sends, [3, 0], "Program 0 sent 1, 2, 0");
        assert_eq!(d.queue[1].len(), 3);
        assert_eq!(d.queue[0].len(), 0);
        // One step of copy 1 delivers its own first value straight back
        // (snd only appends to the OTHER queue; copy 1's backlog stands).
        d.step(1);
        assert_eq!(d.sends, [3, 1]);
        assert_eq!(d.queue[0].len(), 1);
        assert_eq!(d.queue[1].len(), 3);
        d.run();
        // Each sent exactly three times (1, 2, own ID).
        assert_eq!(d.sends, [3, 3]);
        // a=1, b=2 for both; c holds the OTHER program's ID.
        assert_eq!((d.regs[0].get(&'a'), d.regs[0].get(&'b'), d.regs[0].get(&'c')), (Some(&1), Some(&2), Some(&1)));
        assert_eq!((d.regs[1].get(&'a'), d.regs[1].get(&'b'), d.regs[1].get(&'c')), (Some(&1), Some(&2), Some(&0)));
        // Deadlocked at the fourth rcv with nothing left anywhere.
        assert_eq!((d.pc[0], d.pc[1]), (6, 6), "sitting on 'rcv d'");
        assert!(!d.can_act(0) && !d.can_act(1));
        assert!(d.queue[0].is_empty() && d.queue[1].is_empty());
    }

    /// "Each program also has its own program ID (one 0 and the other
    /// 1); the register p should begin with this value" — and every other
    /// register reads as zero before first use.
    #[test]
    fn program_id_seed_and_zero_init() {
        let d = Duo::new(parse_duet("snd p").unwrap());
        assert_eq!(d.regs[0].get(&'p').copied(), Some(0));
        assert_eq!(d.regs[1].get(&'p').copied(), Some(1));
        assert_eq!(val(&d.regs[0], Arg::Reg('q')), 0);
        assert_eq!(val(&d.regs[1], Arg::Reg('q')), 0);
    }

    /// FIFO delivery and cross-wiring, traced to the end: four sends per
    /// copy (1, 2, 3, own ID), then each copy drains the OTHER copy's
    /// exact send order before falling off the end.
    #[test]
    fn fifo_order_and_cross_wiring() {
        let prog = parse_duet("\
snd 1
snd 2
snd 3
snd p
rcv a
rcv b
rcv c
rcv d")
        .expect("parses");
        let mut d = Duo::new(prog);
        d.run();
        assert_eq!(d.sends, [4, 4]);
        // Copy 0 received what copy 1 sent: 1, 2, 3, 1.
        assert_eq!((d.regs[0].get(&'a'), d.regs[0].get(&'b'), d.regs[0].get(&'c'), d.regs[0].get(&'d')), (Some(&1), Some(&2), Some(&3), Some(&1)));
        // Copy 1 received what copy 0 sent: 1, 2, 3, 0.
        assert_eq!((d.regs[1].get(&'a'), d.regs[1].get(&'b'), d.regs[1].get(&'c'), d.regs[1].get(&'d')), (Some(&1), Some(&2), Some(&3), Some(&0)));
        // Both fell off the far end: terminated, not deadlocked.
        assert!(!d.can_act(0) && !d.can_act(1));
        assert_eq!((d.pc[0], d.pc[1]), (8, 8));
    }

    /// Real-input Part-Two anchors, independently reproduced by a
    /// separate Node implementation under three different fair schedules
    /// (all agreeing): program 1 sends 7493 times while program 0 sends
    /// 7620, and the pair deadlocks with both copies sitting on the
    /// index-21 `rcv b` line and empty queues.
    #[test]
    fn real_input_part_two() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        let prog = parse_duet(&txt).expect("parses");
        let mut d = Duo::new(prog);
        d.run();
        assert_eq!(d.sends, [7620, 7493]);
        assert_eq!((d.pc[0], d.pc[1]), (21, 21));
        assert!(!d.can_act(0) && !d.can_act(1));
        assert!(d.queue[0].is_empty() && d.queue[1].is_empty());
        assert_eq!(part_two(&txt), Some(7493));
    }
}

fn main() {
    let input = load_input();
    match part_one(&input) {
        Some(freq) => println!("Part A (recovered frequency) : {}", freq),
        None => {
            eprintln!("no recovery");
            std::process::exit(1);
        }
    }
    match part_two(&input) {
        Some(n) => println!("Part B (times program 1 sent a value) : {}", n),
        None => {
            eprintln!("unparsable input for part two");
            std::process::exit(1);
        }
    }
}