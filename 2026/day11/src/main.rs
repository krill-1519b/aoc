use std::path::PathBuf;

/// An instruction's action, before any condition is applied.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    /// acc = acc + X
    Add(i128),
    /// acc = X - acc
    SubFrom(i128),
}

/// The optional guard that decides whether an instruction runs.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cond {
    /// ... if acc < Y
    LessThan(i128),
    /// ... if acc > Y
    GreaterThan(i128),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Instr {
    op: Op,
    cond: Option<Cond>,
}

fn parse(text: &str) -> Vec<Instr> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_line)
        .collect()
}

fn parse_line(line: &str) -> Instr {
    let line = line.trim();
    let rest = match line.strip_prefix("acc = ") {
        Some(r) => r,
        None => panic!("unrecognized instruction: {line:?}"),
    };
    // Peel the optional "... if acc {<|>} N" suffix off the tail.
    let (head, cond_text) = match rest.find(" if ") {
        Some(i) => (&rest[..i], Some(&rest[i + 4..])),
        None => (rest, None),
    };
    let op = if let Some(x) = head.strip_prefix("acc + ") {
        Op::Add(num(x, line))
    } else if let Some(x) = head.strip_suffix(" - acc") {
        Op::SubFrom(num(x, line))
    } else {
        panic!("unrecognized instruction: {line:?}");
    };
    let cond = match cond_text {
        None => None,
        Some(c) => Some({
            let c = match c.strip_prefix("acc ") {
                Some(c) => c,
                None => panic!("bad condition in {line:?}"),
            };
            if let Some(y) = c.strip_prefix("< ") {
                Cond::LessThan(num(y, line))
            } else if let Some(y) = c.strip_prefix("> ") {
                Cond::GreaterThan(num(y, line))
            } else {
                panic!("bad condition in {line:?}");
            }
        })
    };
    Instr { op, cond }
}

fn num(s: &str, line: &str) -> i128 {
    s.trim()
        .parse::<i128>()
        .unwrap_or_else(|_| panic!("bad number in {line:?}: {s:?}"))
}

/// Execute every instruction top to bottom from `start`, returning final acc.
fn run(prog: &[Instr], start: i128) -> i128 {
    let mut acc = start;
    for ins in prog {
        let enabled = match ins.cond {
            None => true,
            Some(Cond::LessThan(y)) => acc < y,
            Some(Cond::GreaterThan(y)) => acc > y,
        };
        if enabled {
            acc = match ins.op {
                Op::Add(x) => acc + x,
                Op::SubFrom(x) => x - acc,
            };
        }
    }
    acc
}

fn locate(input: &str, item: i128) -> i128 {
    run(&parse(input), item)
}

const ITEM_NUMBER: i128 = 2026;

// ---- Part Two: every location ID that produces ITEM_NUMBER ----
// The forward map is deterministic but branch-dependent, so instead of
// searching starts, pull the target backwards through the program: keep the
// set of accumulator values each program point may hold on SOME successful
// run, represented as disjoint closed integer intervals.

/// Proxy for +/- infinity. Genuine endpoints stay many orders of magnitude
/// below this, so anything pinned exactly to it would signal a bug.
const NEG_INF: i128 = -(1 << 100);
const POS_INF: i128 = 1 << 100;

/// Sorted, pairwise-disjoint (non-adjacent) closed integer intervals.
type Set = Vec<(i128, i128)>;

fn norm(mut v: Vec<(i128, i128)>) -> Set {
    v.sort_unstable();
    let mut out: Set = Vec::with_capacity(v.len());
    for (a, b) in v {
        match out.last_mut() {
            Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn clip(s: &Set, lo: i128, hi: i128) -> Set {
    let mut out = Vec::new();
    for &(a, b) in s {
        let (a, b) = (a.max(lo), b.min(hi));
        if a <= b {
            out.push((a, b));
        }
    }
    out
}

fn shift(s: &Set, d: i128) -> Set {
    norm(
        s.iter()
            .map(|&(a, b)| {
                (
                    a.checked_add(d).expect("interval overflow"),
                    b.checked_add(d).expect("interval overflow"),
                )
            })
            .collect(),
    )
}

/// x -> -x over a set.
fn negate(s: &Set) -> Set {
    norm(s.iter().map(|&(a, b)| (-b, -a)).collect())
}

fn union(a: &Set, b: &Set) -> Set {
    let mut v = a.clone();
    v.extend_from_slice(b);
    norm(v)
}

/// The values of `acc` at the START of `ins` that make the rest of the
/// program finish inside `s` (the values admissible AFTER `ins`).
///
/// Run branch: op(x) in s and guard(x) holds. Skip branch: guard fails, so
/// acc passes through unchanged and x itself must be in s.
fn pre_image(s: &Set, ins: &Instr) -> Set {
    let ran: Set = match ins.op {
        Op::Add(x) => shift(s, -x),
        Op::SubFrom(x) => shift(&negate(s), x),
    };
    let ran = match ins.cond {
        None => ran,
        Some(Cond::LessThan(y)) => clip(&ran, NEG_INF, y - 1),
        Some(Cond::GreaterThan(y)) => clip(&ran, y + 1, POS_INF),
    };
    let skipped: Set = match ins.cond {
        None => vec![],
        Some(Cond::LessThan(y)) => clip(s, y, POS_INF),
        Some(Cond::GreaterThan(y)) => clip(s, NEG_INF, y),
    };
    union(&ran, &skipped)
}

/// Every integer start value that ends the program holding `target`.
fn solve_starts(input: &str, target: i128) -> Set {
    let mut s: Set = vec![(target, target)];
    for ins in parse(input).iter().rev() {
        s = pre_image(&s, ins);
    }
    s
}

#[cfg(test)]
fn solutions(input: &str, target: i128) -> Vec<i128> {
    let mut out = Vec::new();
    for &(a, b) in &solve_starts(input, target) {
        out.extend(a..=b);
    }
    out
}

fn count(solutions_set: &Set) -> i128 {
    solutions_set.iter().map(|&(a, b)| b - a + 1).sum()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .into_iter()
        .map(PathBuf::from)
        .find(|p| p.exists())
        .expect("no input.txt found (cwd or crate dir)");
    let input = std::fs::read_to_string(&path).expect("read input.txt");
    println!(
        "Part A (location ID of item {}): {}",
        ITEM_NUMBER,
        locate(&input, ITEM_NUMBER)
    );
    let set = solve_starts(&input, ITEM_NUMBER);
    println!("Part B (location IDs producing item {}): {}", ITEM_NUMBER, count(&set));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    // Statement: running the example on item number 2026 produces 3545.
    #[test]
    fn statement_example() {
        assert_eq!(locate(EXAMPLE, 2026), 3545);
    }

    // Statement prose: with acc 11, `acc = acc + -3` gives 8; then
    // `acc = 93 - acc` gives 85.
    #[test]
    fn prose_both_ops() {
        assert_eq!(locate("acc = acc + -3", 11), 8);
        assert_eq!(locate("acc = acc + -3\nacc = 93 - acc", 11), 85);
    }

    // Statement prose: with acc 90, `acc = acc + 10 if acc < 100` gives 100,
    // and a second run leaves 100 alone.
    #[test]
    fn prose_guard() {
        let guard = "acc = acc + 10 if acc < 100";
        assert_eq!(locate(guard, 90), 100);
        assert_eq!(locate(&format!("{guard}\n{guard}"), 90), 100);
        // Guard false at the start value: instruction is skipped entirely.
        assert_eq!(locate(guard, 100), 100);
    }

    #[test]
    fn parser_shapes() {
        let prog = parse("acc = 42 - acc if acc > 7");
        assert_eq!(
            prog,
            vec![Instr {
                op: Op::SubFrom(42),
                cond: Some(Cond::GreaterThan(7)),
            }]
        );
        let prog = parse("acc = acc + -5");
        assert_eq!(prog, vec![Instr { op: Op::Add(-5), cond: None }]);
    }

    // Statement: exactly 40 location IDs produce item number 2026 on the
    // example program; the list is reproduced verbatim from the puzzle page.
    #[test]
    fn part_two_statement_example() {
        let expected: Vec<i128> = vec![
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449,
            450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489,
            490, 495, 496, 497, 498, 503, 504, 507,
        ];
        assert_eq!(expected.len(), 40);
        assert_eq!(solutions(EXAMPLE, 2026), expected);
    }

    // Every found solution must forward-simulate back to the target...
    #[test]
    fn solutions_round_trip_on_example() {
        for x in solutions(EXAMPLE, 2026) {
            assert_eq!(locate(EXAMPLE, x), 2026, "start {x}");
        }
    }

    // ...and nearby non-solutions must not.
    #[test]
    fn gaps_between_solutions_stay_out() {
        let sol = solutions(EXAMPLE, 2026);
        for probe in [411, 413, 414, 417, 500, 508, 511, 2026, -12, 0] {
            assert!(!sol.contains(&probe), "probe {probe} wrongly accepted");
            assert_ne!(locate(EXAMPLE, probe), 2026, "probe {probe} reaches target");
        }
    }
}