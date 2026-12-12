use std::env;
use std::fs;

/// One captured sample: register snapshot, the instruction executed, and
/// the resulting snapshot.
#[derive(Clone, Debug)]
struct Sample {
    before: [i64; 4],
    op: usize,
    a: i64,
    b: i64,
    c: usize,
    after: [i64; 4],
}

/// The sixteen candidate opcode behaviors, in manual order: addr, addi,
/// mulr, muli, banr, bani, borr, bori, setr, seti, gtir, gtri, gtrr,
/// eqir, eqri, eqrr. Each takes A, B, C and the register file and returns
/// the new value of register C.
const OPCODE_NAMES: [&str; 16] = [
    "addr", "addi", "mulr", "muli", "banr", "bani", "borr", "bori", "setr", "seti", "gtir",
    "gtri", "gtrr", "eqir", "eqri", "eqrr",
];

fn exec(op: usize, a: i64, b: i64, c: usize, regs: &[i64]) -> i64 {
    // Only read registers where the opcode's semantics call for them: A or
    // B may legitimately be out-of-range immediates otherwise.
    match op {
        0 => regs[a as usize] + regs[b as usize], // addr
        1 => regs[a as usize] + b,                // addi
        2 => regs[a as usize] * regs[b as usize], // mulr
        3 => regs[a as usize] * b,                // muli
        4 => regs[a as usize] & regs[b as usize], // banr
        5 => regs[a as usize] & b,                // bani
        6 => regs[a as usize] | regs[b as usize], // borr
        7 => regs[a as usize] | b,                // bori
        8 => regs[a as usize],                    // setr
        9 => a,                                   // seti
        10 => (a > regs[b as usize]) as i64,      // gtir
        11 => (regs[a as usize] > b) as i64,      // gtri
        12 => (regs[a as usize] > regs[b as usize]) as i64, // gtrr
        13 => (a == regs[b as usize]) as i64,     // eqir
        14 => (regs[a as usize] == b) as i64,     // eqri
        15 => (regs[a as usize] == regs[b as usize]) as i64, // eqrr
        _ => unreachable!("opcode out of range"),
    }
}

/// Runs candidate `op` against `before` and checks whether register C ends
/// up matching `after` (only C can change). A behavior that would read an
/// operand out of register range could not have executed the instruction,
/// so it never matches.
fn matches(sample: &Sample, op: usize) -> bool {
    // Behaviors taking A as an immediate: seti, gtir, eqir.
    let imm_a = matches!(op, 9 | 10 | 13);
    // Behaviors reading B as a register index (excludes immediate-B and
    // B-ignored behaviors).
    let reg_b = matches!(op, 0 | 2 | 4 | 6 | 10 | 12 | 13 | 15);
    if !imm_a && !(0..4).contains(&sample.a) {
        return false;
    }
    if reg_b && !(0..4).contains(&(sample.b as usize)) {
        return false;
    }
    let mut regs = sample.before;
    regs[sample.c] = exec(op, sample.a, sample.b, sample.c, &regs);
    regs == sample.after
}

/// Parses the input: three-line samples ("Before: [...]", instruction,
/// "After: [...]") separated by blank lines, followed by the test program
/// (bare instruction lines).
fn parse(input: &str) -> (Vec<Sample>, Vec<(usize, i64, i64, usize)>) {
    let mut samples = Vec::new();
    let mut program = Vec::new();
    let mut lines = input.lines().filter(|l| !l.trim().is_empty());
    while let Some(line) = lines.next() {
        if let Some(rest) = line.strip_prefix("Before:") {
            let before = parse_regs(rest);
            let instr = lines.next().expect("instruction after Before");
            let (op, a, b, c) = parse_instr(instr);
            let after_line = lines.next().expect("After line");
            let after = parse_regs(after_line.strip_prefix("After:").expect("After prefix"));
            samples.push(Sample { before, op, a, b, c, after });
        } else {
            let (op, a, b, c) = parse_instr(line);
            program.push((op, a, b, c));
        }
    }
    (samples, program)
}

fn parse_regs(s: &str) -> [i64; 4] {
    let inner = s.trim().trim_start_matches('[').trim_end_matches(']');
    let mut vals = [0i64; 4];
    for (i, part) in inner.split(',').enumerate() {
        vals[i] = part.trim().parse().expect("register value");
    }
    vals
}

fn parse_instr(s: &str) -> (usize, i64, i64, usize) {
    let mut it = s.split_whitespace();
    (
        it.next().expect("opcode").parse().expect("opcode number"),
        it.next().expect("A").parse().expect("A"),
        it.next().expect("B").parse().expect("B"),
        it.next().expect("C").parse().expect("C"),
    )
}

/// Part A: how many samples behave like three or more opcodes.
fn part_a(samples: &[Sample]) -> usize {
    samples
        .iter()
        .filter(|s| (0..16).filter(|&op| matches(s, op)).count() >= 3)
        .count()
}

/// For each opcode number, the DISTINCT behavior indices consistent with
/// EVERY sample carrying that number (a behavior matching several samples
/// is listed once).
fn candidates(samples: &[Sample]) -> Vec<Vec<usize>> {
    // Start from "consistent with everything" and veto on the first
    // mismatching sample — a candidate must match EVERY sample of its
    // opcode number, not just one.
    let mut compat = vec![vec![true; 16]; 16];
    for s in samples {
        for beh in 0..16 {
            if !matches(s, beh) {
                compat[s.op][beh] = false;
            }
        }
    }
    compat
        .into_iter()
        .map(|row| {
            row.into_iter()
                .enumerate()
                .filter(|(_, ok)| *ok)
                .map(|(beh, _)| beh)
                .collect()
        })
        .collect()
}

/// Assigns each opcode number a behavior index (one per number, no two
/// numbers sharing one) consistent with all candidate sets. Individual
/// opcode numbers may admit several behaviors on their own samples; the
/// assignment as a whole is pinned by mutual exclusion. Returns None if
/// unsatisfiable.
fn identify(cands: &[Vec<usize>]) -> Option<[usize; 16]> {
    fn go(assign: &mut [usize; 16], cands: &[Vec<usize>]) -> bool {
        let unassigned: Vec<usize> = (0..16).filter(|&m| assign[m] == usize::MAX).collect();
        let Some(&n) = unassigned.iter().min_by_key(|&&m| cands[m].len()) else {
            return true; // everything assigned
        };
        if cands[n].is_empty() {
            return false;
        }
        for &beh in &cands[n] {
            if assign.contains(&beh) {
                continue;
            }
            assign[n] = beh;
            if go(assign, cands) {
                return true;
            }
            assign[n] = usize::MAX;
        }
        false
    }
    let mut assign = [usize::MAX; 16];
    go(&mut assign, cands).then_some(assign)
}

/// Counts perfect assignments between opcode numbers and behaviors, giving
/// up after `cap` solutions — used to prove the mapping unique.
fn count_matchings(cands: &[Vec<usize>], cap: usize) -> usize {
    fn go(
        assign: &mut [usize; 16],
        used: &mut [bool; 16],
        cands: &[Vec<usize>],
        cap: usize,
    ) -> usize {
        let unassigned: Vec<usize> = (0..16).filter(|&m| assign[m] == usize::MAX).collect();
        let Some(&n) = unassigned.iter().min_by_key(|&&m| cands[m].len()) else {
            return 1; // everything assigned: one solution found
        };
        if cands[n].is_empty() {
            return 0;
        }
        let mut total = 0;
        for &beh in &cands[n] {
            if used[beh] {
                continue;
            }
            assign[n] = beh;
            used[beh] = true;
            total += go(assign, used, cands, cap);
            used[beh] = false;
            assign[n] = usize::MAX;
            if total >= cap {
                return total;
            }
        }
        total
    }
    let mut assign = [usize::MAX; 16];
    let mut used = [false; 16];
    go(&mut assign, &mut used, cands, cap)
}

/// Executes the test program under the identified mapping and returns
/// register 0 afterwards.
fn run_program(program: &[(usize, i64, i64, usize)], map: &[usize; 16]) -> i64 {
    let mut regs = [0i64; 4];
    for &(op, a, b, c) in program {
        regs[c] = exec(map[op], a, b, c, &regs);
    }
    regs[0]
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
    let (samples, program) = parse(&input);
    println!(
        "Part A ({} of {} samples): {}",
        part_a(&samples),
        samples.len(),
        part_a(&samples)
    );
    let map = identify(&candidates(&samples)).expect("opcode mapping not determined");
    println!("Part B (register 0 after program): {}", run_program(&program, &map));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement's worked example: instruction 9 2 1 2 on [3, 2, 1, 1]
    /// yields [3, 2, 2, 1], which exactly three opcodes produce — mulr,
    /// addi, and seti.
    #[test]
    fn statement_example_matches_three() {
        let sample = Sample {
            before: [3, 2, 1, 1],
            op: 9,
            a: 2,
            b: 1,
            c: 2,
            after: [3, 2, 2, 1],
        };
        let mut matched: Vec<&str> = (0..16)
            .filter(|&op| matches(&sample, op))
            .map(|op| OPCODE_NAMES[op])
            .collect();
        matched.sort_unstable();
        assert_eq!(matched, vec!["addi", "mulr", "seti"]);
        assert_eq!(part_a(&[sample]), 1);
    }

    /// Individual opcode semantics spot-checks (re-derived from the
    /// statement's descriptions).
    #[test]
    fn opcode_semantics() {
        let regs = [9i64, 2, 0, 5];
        // addr 0 1 2 -> 9 + 2 = 11 into r2
        assert_eq!(exec(0, 0, 1, 2, &regs), 11);
        // addi 0 7 3 -> r0 + 7 = 16 into r3
        assert_eq!(exec(1, 0, 7, 3, &regs), 16);
        // mulr 0 1 2 -> 18
        assert_eq!(exec(2, 0, 1, 2, &regs), 18);
        // muli 0 4 2 -> 36
        assert_eq!(exec(3, 0, 4, 2, &regs), 36);
        // banr / bani on 9 & 2 = 0, 9 & 5 = 1
        assert_eq!(exec(4, 0, 3, 0, &[9, 2, 0, 0]), 0);
        assert_eq!(exec(5, 0, 5, 0, &[9, 0, 0, 0]), 1);
        // borr / bori on 9 | 2 = 11, 9 | 6 = 15
        assert_eq!(exec(6, 0, 1, 0, &[9, 2, 0, 0]), 11);
        assert_eq!(exec(7, 0, 6, 0, &[9, 0, 0, 0]), 15);
        // setr copies register A; seti stores value A
        assert_eq!(exec(8, 0, 3, 1, &regs), 9);
        assert_eq!(exec(9, 42, 0, 1, &regs), 42);
        // gtir: value A > register B; gtri: register A > value B; gtrr both
        assert_eq!(exec(10, 10, 0, 0, &[3, 0, 0, 0]), 1); // 10 > 3
        assert_eq!(exec(10, 2, 0, 0, &[3, 0, 0, 0]), 0); // 2 > 3 false
        assert_eq!(exec(11, 0, 5, 0, &[9, 0, 0, 0]), 1); // 9 > 5
        assert_eq!(exec(11, 0, 9, 0, &[9, 0, 0, 0]), 0); // 9 > 9 false
        assert_eq!(exec(12, 0, 1, 0, &[9, 2, 0, 0]), 1); // 9 > 2
        // eqir / eqri / eqrr
        assert_eq!(exec(13, 2, 1, 0, &[9, 2, 0, 0]), 1); // 2 == r1
        assert_eq!(exec(13, 3, 1, 0, &[9, 2, 0, 0]), 0);
        assert_eq!(exec(14, 0, 9, 0, &[9, 0, 0, 0]), 1); // r0 == 9
        assert_eq!(exec(14, 0, 8, 0, &[9, 0, 0, 0]), 0);
        assert_eq!(exec(15, 0, 1, 0, &[9, 9, 0, 0]), 1); // r0 == r1
        assert_eq!(exec(15, 0, 2, 0, &[9, 2, 0, 0]), 0);
    }

    /// Parsing: one sample block plus two program instructions.
    #[test]
    fn parses_samples_and_program() {
        let input = "Before: [3, 2, 1, 1]\n9 2 1 2\nAfter:  [3, 2, 2, 1]\n\n1 2 1 1\n0 1 2 3\n";
        let (samples, program) = parse(input);
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0].before, [3, 2, 1, 1]);
        assert_eq!((samples[0].op, samples[0].a, samples[0].b, samples[0].c), (9, 2, 1, 2));
        assert_eq!(samples[0].after, [3, 2, 2, 1]);
        assert_eq!(program, vec![(1, 2, 1, 1), (0, 1, 2, 3)]);
    }

    #[test]
    fn real_input_shape() {
        let input = load_input();
        let (samples, program) = parse(&input);
        assert!(samples.len() > 100, "expected many samples, got {}", samples.len());
        assert!(!program.is_empty(), "expected a test program");
        for s in &samples {
            for &v in s.before.iter().chain(s.after.iter()) {
                assert!(v >= 0, "negative register value {}", v);
            }
        }
    }

    /// Deterministic LCG for reproducible synthetic samples.
    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *seed >> 33
    }

    /// Ground-truth identification test: opcode number n really implements
    /// behavior PERM[n]; samples generated accordingly must force identify
    /// to recover exactly PERM. Operands are kept in-range per operand
    /// convention (register operands < 4, immediates wide); wide values make
    /// coincidental agreement between distinct behaviors over a whole
    /// sample set vanishingly unlikely.
    #[test]
    fn identify_recovers_known_permutation() {
        const PERM: [usize; 16] = [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
        let mut seed = 0x5EEDu64;
        let mut samples = Vec::new();
        for num in 0..16 {
            let beh = PERM[num];
            // Behaviors taking an immediate A / immediate B.
            let imm_a = matches!(beh, 9 | 10 | 13);
            let imm_b = matches!(beh, 1 | 3 | 5 | 7 | 11 | 14);
            for _ in 0..60 {
                let before = [
                    (lcg(&mut seed) % 1_000_003) as i64,
                    (lcg(&mut seed) % 1_000_003) as i64,
                    (lcg(&mut seed) % 1_000_003) as i64,
                    (lcg(&mut seed) % 1_000_003) as i64,
                ];
                let a = if imm_a { (lcg(&mut seed) % 1_000_003) as i64 } else { (lcg(&mut seed) % 4) as i64 };
                let b = if imm_b { (lcg(&mut seed) % 1_000_003) as i64 } else { (lcg(&mut seed) % 4) as i64 };
                let c = (lcg(&mut seed) % 4) as usize;
                let mut after = before;
                after[c] = exec(beh, a, b, c, &before);
                samples.push(Sample { before, op: num, a, b, c, after });
            }
        }
        let cands = candidates(&samples);
        assert_eq!(count_matchings(&cands, 2), 1, "synthetic instance ambiguous");
        assert_eq!(identify(&cands).expect("unique"), PERM);
    }

    /// Program execution wiring, hand-computed under the identity mapping:
    /// seti 7 into r1, then addi r1+3 into r0 -> register 0 is 10.
    #[test]
    fn run_program_hand_computed() {
        let identity = [0usize, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let program = vec![(9, 7, 0, 1), (1, 1, 3, 0)];
        assert_eq!(run_program(&program, &identity), 10);
    }

    /// On the real input the samples must pin exactly one assignment of
    /// opcode numbers to behaviors (individually some numbers admit several
    /// behaviors; mutual exclusion resolves them), and that assignment must
    /// reproduce every sample.
    #[test]
    fn real_input_forces_unique_mapping() {
        let input = load_input();
        let (samples, program) = parse(&input);
        let cands = candidates(&samples);
        assert_eq!(count_matchings(&cands, 2), 1, "mapping not uniquely determined");
        let map = identify(&cands).expect("unique mapping");
        for s in &samples {
            assert!(matches(s, map[s.op]), "sample {:?} not reproduced by mapping", s);
        }
        let value = run_program(&program, &map);
        assert!(value >= 0, "unexpected negative register 0: {}", value);
    }
}