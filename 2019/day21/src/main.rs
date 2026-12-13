use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

struct Cpu {
    mem: Vec<i64>,
    ip: usize,
    rb: i64,
    inputs: VecDeque<i64>,
    out: Vec<i64>,
    trace: bool,
    rtrace: bool,
    nsteps: u64,
}

impl Cpu {
    fn new(prog_in: &str) -> Self {
        let mem: Vec<i64> = prog_in
            .trim()
            .split(',')
            .map(|s| s.trim().parse().expect("intcode value"))
            .collect();
        Cpu { mem, ip: 0, rb: 0, inputs: VecDeque::new(), out: Vec::new(), trace: false, rtrace: false, nsteps: 0 }
    }

    fn tracing(mut self, on: bool) -> Self {
        self.trace = on;
        self
    }

    fn rtracing(mut self, on: bool) -> Self {
        self.rtrace = on;
        self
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
        if self.trace && self.mem[a] != v && self.nsteps <= 3_000_000 {
            eprintln!("T {} w{}={} (was {})", self.nsteps, a, v, self.mem[a]);
        }
        self.mem[a] = v;
    }

    /// Value of parameter k honoring its mode (immediate returns the raw
    /// operand; position/relative dereference through memory).
    fn param(&mut self, instr: i64, k: usize) -> i64 {
        let raw = self.read(self.ip as i64 + 1 + k as i64);
        match self.mode(instr, k) {
            1 => {
                if self.rtrace && self.nsteps <= 3_000_000 {
                    eprintln!("T {} R{}imm={}", self.nsteps, k, raw);
                }
                raw
            }
            m => {
                let a = self.addr(raw, m);
                let v = self.read(a);
                if self.rtrace && self.nsteps <= 3_000_000 {
                    eprintln!("T {} R{}[{}]={}", self.nsteps, k, a, v);
                }
                v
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

    fn feed(&mut self, v: i64) {
        self.inputs.push_back(v);
    }

    /// Execute one instruction; false means the program halted (opcode 99).
    fn step(&mut self) -> bool {
        let instr = self.read(self.ip as i64);
        self.nsteps += 1;
        if self.trace && self.nsteps <= 3_000_000 {
            eprintln!("T {} ip={} i={}", self.nsteps, self.ip, instr);
        }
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
                if self.trace && self.nsteps <= 3_000_000 {
                    eprintln!(
                        "T {} OUT {} '{}'",
                        self.nsteps,
                        v,
                        char::from_u32(v.unsigned_abs() as u32).unwrap_or('?')
                    );
                }
                self.out.push(v);
                self.ip += 2;
            }
            5 | 6 => {
                let cond = self.param(instr, 0) != 0;
                let target = self.param(instr, 1);
                let taken = (instr % 100 == 5) == cond;
                if self.trace && self.nsteps <= 3_000_000 {
                    eprintln!("T {} BR cond={} taken={} -> {}", self.nsteps, cond, taken, target);
                }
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
/// Outcome of one springdroid survey run over the hull.
#[derive(Debug)]
enum Survey {
    /// The droid fell into space; carries the ASCII frames it emitted.
    Fell(String),
    /// The droid crossed and reported hull damage.
    Damaged(i64),
}

/// Feed the springscript lines plus the ending command (`WALK` or `RUN`) to
/// the Intcode program and run to halt (or `budget` instructions). Values
/// outside the ASCII range are the damage report; anything else is
/// prompt/death-render text. Returns Err on budget exhaustion; a damage
/// output ends the run immediately even if the program would otherwise keep
/// ticking.
fn run_survey(program: &str, script: &[String], ending: &str, budget: u64) -> Result<Survey, ()> {
    let trace = std::env::var("D21_TRACE").is_ok();
    let rtrace = std::env::var("D21_RTRACE").is_ok();
    let dump_at: Option<u64> = std::env::var("D21_DUMP").ok().and_then(|s| s.parse().ok());
    let mut cpu = Cpu::new(program).tracing(trace).rtracing(rtrace);
    let mut lines: Vec<String> = script.to_vec();
    lines.push(ending.to_string());
    for line in &lines {
        for b in line.bytes() {
            cpu.feed(i64::from(b));
        }
        cpu.feed(10);
    }
    let mut steps = 0u64;
    loop {
        if !cpu.step() {
            break;
        }
        steps += 1;
        if dump_at == Some(steps) {
            for (a, &v) in cpu.mem.iter().enumerate() {
                if v != 0 {
                    eprintln!("M {}={}", a, v);
                }
            }
        }
        if steps > budget {
            return Err(());
        }
        // Success signal can arrive while the sim keeps looping; check as we
        // go instead of waiting for a halt that may never come. Outside the
        // printable-ASCII band in EITHER direction counts as the damage report.
        if let Some(&v) = cpu.out.last() {
            if v > 127 || v < 0 {
                return Ok(Survey::Damaged(v));
            }
        }
    }
    let mut ascii = String::new();
    let mut damage: Option<i64> = None;
    for &v in &cpu.out {
        if v > 127 || v < 0 {
            damage = Some(v);
        } else if let Some(c) = char::from_u32(v as u32) {
            ascii.push(c);
        }
    }
    Ok(match damage {
        Some(d) => Survey::Damaged(d),
        None => Survey::Fell(ascii),
    })
}

const REG_NAMES: [&str; 6] = ["A", "B", "C", "D", "T", "J"];
/// Source registers including the extended RUN-mode sensors E–I.
const REG_NAMES_ALL: [&str; 11] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "T", "J"];

/// One enumerated program: its instruction lines and the J truth table it
/// computes (bit a of the table = J when sensors read as assignment a, with
/// bit0=A, bit1=B, bit2=C, bit3=D).
struct Candidate {
    depth: usize,
    jtable: u16,
    lines: Vec<String>,
}

/// Apply one springscript op to a (T, J) register-pair state. Both registers
/// reset to false at the start of every tick (proven empirically), so the
/// per-tick effect is a pure function of the sensor assignment: simulate all
/// 16 assignments independently. Op encoding: kind*12 + x*2 + y with
/// kind 0=AND 1=OR 2=NOT, x over REG_NAMES, y over T/J.
fn apply_op(t: u16, j: u16, op: u8) -> (u16, u16) {
    let kind = op / 12;
    let x = (op / 2) % 6;
    let y = op % 2;
    let bit = |reg: u8, a: u16| -> bool {
        match reg {
            0..=3 => (a >> reg) & 1 == 1,
            4 => (t >> a) & 1 == 1,
            _ => (j >> a) & 1 == 1,
        }
    };
    let mut nt = t;
    let mut nj = j;
    for a in 0..16u16 {
        let xv = bit(x, a);
        // Destination register's current value: y selects T (code 4) or J (code 5).
        let yv = bit(if y == 0 { 4 } else { 5 }, a);
        let r = match kind {
            0 => xv && yv,
            1 => xv || yv,
            _ => !xv,
        };
        let mask = 1u16 << a;
        if y == 0 {
            nt = if r { nt | mask } else { nt & !mask };
        } else {
            nj = if r { nj | mask } else { nj & !mask };
        }
    }
    (nt, nj)
}

fn op_to_line(op: u8) -> String {
    let kw = ["AND", "OR", "NOT"][op as usize / 12];
    let x = REG_NAMES[(op as usize / 2) % 6];
    let y = if op % 2 == 0 { "T" } else { "J" };
    format!("{kw} {x} {y}")
}

/// BFS over reachable (T, J) register-pair states; collects the shortest
/// program computing each distinct J truth table within `max_ops` instructions.
fn enumerate(max_ops: usize, state_cap: usize) -> Vec<Candidate> {
    let start: u32 = 0; // t=0, j=0
    let mut parent: HashMap<u32, (u32, u8)> = HashMap::new();
    let mut depth_of: HashMap<u32, usize> = HashMap::new();
    let mut best_by_j: HashMap<u16, Candidate> = HashMap::new();
    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(start);
    depth_of.insert(start, 0);
    while let Some(s) = queue.pop_front() {
        let d = depth_of[&s];
        let t = (s >> 16) as u16;
        let j = s as u16;
        if d > 0 {
            best_by_j
                .entry(j)
                .or_insert_with(|| Candidate { depth: d, jtable: j, lines: reconstruct(s, &parent) });
        }
        if d == max_ops || parent.len() > state_cap {
            continue;
        }
        for op in 0..36u8 {
            let (nt, nj) = apply_op(t, j, op);
            let ns = ((nt as u32) << 16) | nj as u32;
            if ns == start || parent.contains_key(&ns) {
                continue;
            }
            parent.insert(ns, (s, op));
            depth_of.insert(ns, d + 1);
            queue.push_back(ns);
        }
    }
    let mut cands: Vec<Candidate> = best_by_j.into_values().collect();
    cands.sort_by_key(|c| (c.depth, c.jtable));
    cands
}

fn reconstruct(state: u32, parent: &HashMap<u32, (u32, u8)>) -> Vec<String> {
    let mut lines = Vec::new();
    let mut s = state;
    while let Some(&(p, op)) = parent.get(&s) {
        lines.push(op_to_line(op));
        s = p;
    }
    lines.reverse();
    lines
}

/// Level-synchronized BFS over (T,J) states reporting growth per depth: how
/// large is the true reachable space, and did the old 3M cap truncate it?
fn enum_stats(max_ops: usize, cap: usize) {
    let mut seen: HashSet<u32> = HashSet::new();
    let mut jseen: HashSet<u16> = HashSet::new();
    let mut frontier: Vec<u32> = vec![0];
    seen.insert(0);
    jseen.insert(0);
    for depth in 1..=max_ops {
        let mut next: Vec<u32> = Vec::new();
        for &s in &frontier {
            let t = (s >> 16) as u16;
            let j = s as u16;
            for op in 0..36u8 {
                let (nt, nj) = apply_op(t, j, op);
                let ns = ((nt as u32) << 16) | nj as u32;
                if seen.insert(ns) {
                    jseen.insert(nj);
                    next.push(ns);
                }
            }
        }
        println!(
            "depth {depth}: +{} states, {} total, {} distinct J tables",
            next.len(),
            seen.len(),
            jseen.len()
        );
        if seen.len() > cap {
            println!("CAP EXCEEDED at depth {depth} — space larger than {cap}");
            return;
        }
        if next.is_empty() {
            println!("closure reached at depth {depth}");
            break;
        }
        frontier = next;
    }
    let mut tables: Vec<u16> = jseen.into_iter().collect();
    tables.sort_unstable();
    for t in &tables {
        println!("TABLE {:04x}", t);
    }
    println!("finished all {max_ops} depths: {} states, {} J tables", seen.len(), tables.len());
}

/// Greedy beam search evaluated directly on the VM: terrain is dynamic, so
/// only real runs give true fitness (output chars ≈ survival time).
fn beam(program: &str, width: usize, ending: &str) {
    // Source registers: WALK mode sees A–D plus T/J; RUN adds E–I.
    let sources: Vec<u8> = if ending == "RUN" {
        (0..=10).collect()
    } else {
        vec![0, 1, 2, 3, 9, 10]
    };
    let seeds: Vec<Vec<String>> = [
        vec![],
        vec!["NOT A J".to_string()],
        vec!["NOT D J".to_string()],
        vec![
            "NOT A J".to_string(),
            "NOT B T".to_string(),
            "AND T J".to_string(),
            "NOT C T".to_string(),
            "AND T J".to_string(),
            "AND D J".to_string(),
        ],
        vec![
            "NOT A J".to_string(),
            "NOT B T".to_string(),
            "OR T J".to_string(),
            "NOT C T".to_string(),
            "OR T J".to_string(),
        ],
        vec![
            "NOT A J".to_string(),
            "NOT B T".to_string(),
            "OR T J".to_string(),
        ],
        vec![
            "NOT B J".to_string(),
            "NOT C T".to_string(),
            "OR T J".to_string(),
        ],
        vec![
            "NOT A J".to_string(),
            "NOT B T".to_string(),
            "OR T J".to_string(),
            "NOT C T".to_string(),
            "OR T J".to_string(),
            "AND D J".to_string(),
        ],
    ]
    .iter()
    .map(|s| s.clone())
    .collect();
    let mut seen: HashSet<String> = HashSet::new();
    let mut current: Vec<(Vec<String>, i64)> = Vec::new();
    for prog in &seeds {
        let key = prog.join(";");
        if seen.insert(key.clone()) {
            let fit = eval_fit(program, prog, ending);
            if let Some(f) = fit {
                current.push((prog.clone(), f));
            }
        }
    }
    let mut total_evals = current.len();
    for depth in 1..=15 {
        let mut next: Vec<(Vec<String>, i64)> = Vec::new();
        for (prog, _) in &current {
            if prog.len() >= 15 {
                continue;
            }
            for kind in 0..3u8 {
                for &x in &sources {
                    for y in 0..2u8 {
                        let mut lines = prog.clone();
                        lines.push(format!(
                            "{} {} {}",
                            ["AND", "OR", "NOT"][kind as usize],
                            REG_NAMES_ALL[x as usize],
                            if y == 0 { "T" } else { "J" }
                        ));
                        let key = lines.join(";");
                        if !seen.insert(key) {
                            continue;
                        }
                        total_evals += 1;
                        match eval_fit(program, &lines, ending) {
                            Some(WIN) => {
                                println!(
                                    "WINNER after {total_evals} evals, {} instructions:",
                                    lines.len()
                                );
                                for l in &lines {
                                    println!("  {l}");
                                }
                                return;
                            }
                            Some(f) => next.push((lines, f)),
                            None => {}
                        }
                    }
                }
            }
        }
        if next.is_empty() {
            println!("beam exhausted at depth {depth} after {total_evals} evals");
            return;
        }
        next.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.len().cmp(&b.0.len())));
        next.dedup_by(|a, b| a.0 == b.0);
        current.truncate(0);
        current.extend(next.into_iter().take(width));
        println!(
            "depth {depth}: {} candidates kept, best fitness {}, evals {total_evals}",
            current.len(),
            current[0].1
        );
    }
    println!("no winner within 15 ops / {total_evals} evals");
}

const WIN: i64 = i64::MAX;

/// Evaluate one program on the VM; None on panic/budget exhaustion,
/// WIN on damage report, else output-char count as survival proxy.
fn eval_fit(program: &str, lines: &[String], ending: &str) -> Option<i64> {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_survey(program, lines, ending, 20_000_000)
    }));
    match outcome {
        Ok(Ok(Survey::Damaged(_))) => Some(WIN),
        Ok(Ok(Survey::Fell(s))) => Some(s.chars().count() as i64),
        _ => None,
    }
}

fn search(program: &str) {
    let cands = enumerate(15, 3_000_000);
    println!("distinct J functions reachable within 15 ops: {}", cands.len());
    let mut tested = 0usize;
    for c in &cands {
        // Never-jump (all-false table) is known dead on arrival.
        if c.jtable == 0 {
            continue;
        }
        tested += 1;
        if tested % 500 == 0 {
            eprintln!("tested {tested}...");
        }
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_survey(program, &c.lines, "WALK", 20_000_000)
        }));
        match outcome {
            Ok(Ok(Survey::Damaged(d))) => {
                println!("SURVIVED with {} instructions:", c.lines.len());
                for l in &c.lines {
                    println!("  {l}");
                }
                println!("HULL DAMAGE: {d}");
                return;
            }
            Ok(Err(())) => eprintln!("budget exhausted on {:?}", c.lines),
            Ok(Ok(Survey::Fell(_))) => {
                eprintln!(
                    "fell: J={:04x} depth={} ops={}",
                    c.jtable,
                    c.depth,
                    c.lines.len()
                );
            }
            Err(_) => eprintln!("panic on {:?}", c.lines),
        }
    }
    println!("no surviving program found among {tested} candidates");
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let program = load_input();
    if args.first().map(String::as_str) == Some("--search") {
        search(&program);
        return;
    }
    if args.first().map(String::as_str) == Some("--beam") {
        let width: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(300);
        let ending = args.get(2).map(String::as_str).unwrap_or("WALK");
        beam(&program, width, ending);
        return;
    }
    if args.first().map(String::as_str) == Some("--enumstats") {
        let max_ops: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(15);
        let cap: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(50_000_000);
        enum_stats(max_ops, cap);
        return;
    }
    // Debug: apply a sequence of op ids through the real apply_op and print
    // the (T,J) mask state after each hop.
    if args.first().map(String::as_str) == Some("--chain") {
        let mut t = 0u16;
        let mut j = 0u16;
        println!("start t={t:04x} j={j:04x}");
        for a in &args[1..] {
            let op: u8 = match a.parse() {
                Ok(v) => v,
                Err(_) => continue,
            };
            let (nt, nj) = apply_op(t, j, op);
            t = nt;
            j = nj;
            println!("op {op:>2} ({:>10}) -> t={t:04x} j={j:04x}", op_to_line(op));
        }
        return;
    }
    // Default: solve both parts with the winning springscripts.
    // Part A: J = (¬A ∨ ¬B ∨ ¬C) ∧ D — jump when a hole lies within three
    // tiles ahead, but only if tile four out (the landing spot) is ground.
    // Part B: same core, plus a ¬A bypass and an extra conjunct on sensor H
    // found by beam search over the extended-sensor (E–I) instruction set;
    // the RUN hull window differs from WALK's, so the Part A script alone
    // falls through.
    if args.is_empty() {
        for (label, lines, ending) in [
            (
                "Part A",
                &[
                    "NOT A J",
                    "NOT B T",
                    "OR T J",
                    "NOT C T",
                    "OR T J",
                    "AND D J",
                ][..],
                "WALK",
            ),
            (
                "Part B",
                &[
                    "NOT A J",
                    "NOT B T",
                    "OR T J",
                    "NOT C T",
                    "OR T J",
                    "AND D J",
                    "NOT A T",
                    "OR T J",
                    "OR H T",
                    "AND T J",
                ][..],
                "RUN",
            ),
        ] {
            let script: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
            match run_survey(&program, &script, ending, 50_000_000) {
                Ok(Survey::Damaged(d)) => println!("{label} ({ending} mode): {d}"),
                Ok(other) => println!("{label}: unexpected outcome {other:?}"),
                Err(()) => println!("{label}: budget exceeded"),
            }
        }
        return;
    }
    // Debug harnesses: `--run SCRIPT` (RUN mode) or SCRIPT alone (WALK mode);
    // semicolon-separated springscript lines.
    let (ending, script_arg) = if args.first().map(String::as_str) == Some("--run") {
        ("RUN", args.get(1))
    } else {
        ("WALK", args.first())
    };
    let script: Vec<String> = script_arg
        .map(|s| s.split(';').map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
        .unwrap_or_default();
    match run_survey(&program, &script, ending, 50_000_000) {
        Ok(Survey::Damaged(d)) => println!("DAMAGE REPORTED: {d}"),
        Ok(Survey::Fell(frames)) => {
            println!("-- fell into space; {} output chars --", frames.len());
            print!("{frames}");
        }
        Err(()) => println!("-- did not finish within budget --"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The seven rendered frames the statement prints for `NOT D J` + WALK
    /// (the `<em>@</em>` markup in the HTML stripped; lines verbatim).
    const NOT_D_J_FRAMES: [&str; 28] = [
        ".................", ".................", "@................", "#####.###########",
        ".................", ".................", ".@...............", "#####.###########",
        ".................", "..@..............", ".................", "#####.###########",
        "...@.............", ".................", ".................", "#####.###########",
        ".................", "....@............", ".................", "#####.###########",
        ".................", ".................", ".....@...........", "#####.###########",
        ".................", ".................", ".................", "#####@###########",
    ];

    #[test]
    fn not_d_j_reproduces_statement_example() {
        let program = load_input();
        let outcome = run_survey(&program, &["NOT D J".to_string()], "WALK", 50_000_000).unwrap();
        let ascii = match outcome {
            Survey::Fell(a) => a,
            other => panic!("expected a fall, got {other:?}"),
        };
        let lines: Vec<&str> = ascii.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let start = lines.iter().position(|l| l.starts_with("Didn't")).expect("death prompt") + 1;
        assert_eq!(&lines[start..], &NOT_D_J_FRAMES);
    }

    #[test]
    fn jump_if_hole_near_and_landing_solid_reports_damage() {
        // (¬A ∨ ¬B ∨ ¬C) ∧ D: jump when a hole lies within three tiles, but
        // only when the tile four out — the landing spot — is ground.
        let program = load_input();
        let script: Vec<String> = [
            "NOT A J",
            "NOT B T",
            "OR T J",
            "NOT C T",
            "OR T J",
            "AND D J",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        match run_survey(&program, &script, "WALK", 50_000_000).unwrap() {
            Survey::Damaged(d) => assert_eq!(d, 19_355_645),
            other => panic!("expected a damage report, got {other:?}"),
        }
    }

    #[test]
    fn run_mode_extended_sensors_report_damage() {
        // RUN mode reveals holes further ahead (window #####.#.##..#####);
        // beam search found this script: Part A core plus ¬A bypass and an
        // extra conjunct on sensor H. Final J per tick:
        //   ((¬A∨¬B∨¬C)∧D ∨ ¬A) ∧ (¬A ∨ H)
        let program = load_input();
        let script: Vec<String> = [
            "NOT A J",
            "NOT B T",
            "OR T J",
            "NOT C T",
            "OR T J",
            "AND D J",
            "NOT A T",
            "OR T J",
            "OR H T",
            "AND T J",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        match run_survey(&program, &script, "RUN", 50_000_000).unwrap() {
            Survey::Damaged(d) => assert_eq!(d, 1_137_899_149),
            other => panic!("expected a damage report, got {other:?}"),
        }
    }
}