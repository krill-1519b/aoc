use std::collections::HashMap;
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

/// Comparison operators usable in an instruction's condition clause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cmp {
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
    Neq,
}

impl Cmp {
    fn from_token(tok: &str) -> Option<Cmp> {
        Some(match tok {
            "<" => Cmp::Lt,
            ">" => Cmp::Gt,
            "<=" => Cmp::Le,
            ">=" => Cmp::Ge,
            "==" => Cmp::Eq,
            "!=" => Cmp::Neq,
            _ => return None,
        })
    }

    fn holds(self, lhs: i64, rhs: i64) -> bool {
        match self {
            Cmp::Lt => lhs < rhs,
            Cmp::Gt => lhs > rhs,
            Cmp::Le => lhs <= rhs,
            Cmp::Ge => lhs >= rhs,
            Cmp::Eq => lhs == rhs,
            Cmp::Neq => lhs != rhs,
        }
    }
}

/// One decoded instruction: modify `target` by `delta`, but only when the
/// condition on `cond_reg` against `value` holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Instruction {
    target: String,
    delta: i64,
    cond_reg: String,
    cmp: Cmp,
    value: i64,
}

/// Parse the raw instruction list. Each non-blank line must be exactly
/// `<reg> inc|dec <amount> if <reg> <cmp> <value>` (seven whitespace-separated
/// tokens; positional parsing is what makes register names that collide with
/// keywords safe, e.g. a register literally named `if`). Rejects malformed
/// lines, unknown verbs/operators, missing `if`, and i64 overflow.
fn parse_program(input: &str) -> Option<Vec<Instruction>> {
    let mut out = Vec::new();
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() != 7 {
            return None;
        }
        let is_inc = match t[1] {
            "inc" => true,
            "dec" => false,
            _ => return None,
        };
        let amount = t[2].parse::<i64>().ok()?;
        if t[3] != "if" {
            return None;
        }
        let cmp = Cmp::from_token(t[5])?;
        let value = t[6].parse::<i64>().ok()?;
        out.push(Instruction {
            target: t[0].to_owned(),
            delta: if is_inc { amount } else { -amount },
            cond_reg: t[4].to_owned(),
            cmp,
            value,
        });
    }
    (!out.is_empty()).then_some(out)
}

/// Run the whole program from all-zero registers. Returns the final contents
/// of every register that was ever modified, plus the largest value that any
/// register has held at any point ("ever"; the initial 0 counts).
fn execute(program: &[Instruction]) -> (HashMap<String, i64>, i64) {
    let mut regs: HashMap<String, i64> = HashMap::new();
    let mut max_ever = 0;
    for inst in program {
        let cond_val = regs.get(&inst.cond_reg).copied().unwrap_or(0);
        if !inst.cmp.holds(cond_val, inst.value) {
            continue;
        }
        let r = regs.entry(inst.target.clone()).or_insert(0);
        *r = r.saturating_add(inst.delta);
        if *r > max_ever {
            max_ever = *r;
        }
    }
    (regs, max_ever)
}

pub fn part_one(input: &str) -> Option<i64> {
    parse_program(input).map(|prog| {
        let (regs, _) = execute(&prog);
        // Condition-only registers never left 0, so 0 is always a live
        // candidate for the largest final value.
        regs.values().copied().max().unwrap_or(0).max(0)
    })
}

pub fn part_two(input: &str) -> Option<i64> {
    parse_program(input).map(|prog| execute(&prog).1)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Statement example, pinned verbatim:
    //
    //   b inc 5 if a > 1
    //   a inc 1 if b < 5
    //   c dec -10 if a >= 1
    //   c inc -20 if c == 10
    //
    // Walkthrough bullets, verbatim:
    //   * "Because a starts at 0, it is not greater than 1, and so b is not
    //     modified."
    //   * "a is increased by 1 (to 1) because b is less than 5 (it is 0)."
    //   * "c is decreased by -10 (to 10) because a is now greater than or
    //     equal to 1 (it is 1)."
    //   * "c is increased by -20 (to -10) because c is equal to 10."
    //   * "After this process, the largest value in any register is 1."
    const STATEMENT: &str = "b inc 5 if a > 1\na inc 1 if b < 5\nc dec -10 if a >= 1\nc inc -20 if c == 10\n";

    #[test]
    fn statement_walkthrough_and_part_one() {
        let prog = parse_program(STATEMENT).expect("statement parses");
        assert_eq!(
            prog,
            vec![
                Instruction { target: "b".into(), delta: 5, cond_reg: "a".into(), cmp: Cmp::Gt, value: 1 },
                Instruction { target: "a".into(), delta: 1, cond_reg: "b".into(), cmp: Cmp::Lt, value: 5 },
                Instruction { target: "c".into(), delta: 10, cond_reg: "a".into(), cmp: Cmp::Ge, value: 1 },
                Instruction { target: "c".into(), delta: -20, cond_reg: "c".into(), cmp: Cmp::Eq, value: 10 },
            ]
        );

        // Pin the register table after each step: all zeros -> (a=1) ->
        // (a=1,c=10) -> (a=1,c=-10).
        let mut regs: HashMap<String, i64> = HashMap::new();
        for (i, inst) in prog.iter().enumerate() {
            if inst.cmp.holds(regs.get(&inst.cond_reg).copied().unwrap_or(0), inst.value) {
                let r = regs.entry(inst.target.clone()).or_insert(0);
                *r += inst.delta;
            }
            let expected: Vec<(String, i64)> = match i {
                0 => vec![],
                1 => vec![("a".into(), 1)],
                2 => vec![("a".into(), 1), ("c".into(), 10)],
                _ => vec![("a".into(), 1), ("c".into(), -10)],
            };
            let mut got: Vec<(String, i64)> = regs.iter().map(|(k, v)| (k.clone(), *v)).collect();
            got.sort();
            got.sort_by(|x, y| x.0.cmp(&y.0));
            let mut exp = expected;
            exp.sort_by(|x, y| x.0.cmp(&y.0));
            assert_eq!(got, exp, "state after step {}", i + 1);
        }

        assert_eq!(part_one(STATEMENT), Some(1));
    }

    #[test]
    fn dec_of_negative_is_increase() {
        // `c dec -10` moved c from 0 to 10 in the statement walkthrough.
        let prog = parse_program("c dec -10 if a >= 1").expect("parses");
        assert_eq!(prog[0].delta, 10);
        let (regs, _) = execute(&prog);
        // Condition fails (a is 0), so nothing happens.
        assert!(regs.is_empty());
    }

    #[test]
    fn register_named_like_a_keyword() {
        // Positional parsing: a target/condition register may spell `if`.
        let prog = parse_program("if inc 3 if x > 0").expect("parses");
        assert_eq!(prog[0].target, "if");
        let (regs, _) = execute(&prog);
        assert!(regs.is_empty());
        let prog = parse_program("if inc 3 if if == 0").expect("parses");
        let (regs, _) = execute(&prog);
        assert_eq!(regs.get("if").copied(), Some(3));
    }

    #[test]
    fn all_comparison_operators() {
        let cases: &[(&str, bool)] = &[
            ("x inc 1 if a < 0", false),
            ("x inc 1 if a <= 0", true),
            ("x inc 1 if a > 0", false),
            ("x inc 1 if a >= 0", true),
            ("x inc 1 if a == 0", true),
            ("x inc 1 if a != 0", false),
        ];
        for (src, should_modify) in cases {
            let prog = parse_program(src).expect("parses");
            let (regs, _) = execute(&prog);
            if *should_modify {
                assert_eq!(regs.get("x").copied(), Some(1), "{src} should modify");
            } else {
                assert!(regs.is_empty(), "{src} should skip");
            }
        }
    }

    #[test]
    fn condition_reads_unwritten_register_as_zero() {
        let prog = parse_program("z inc 4 if q != 9").expect("parses");
        let (regs, max_ever) = execute(&prog);
        assert_eq!(regs.get("z").copied(), Some(4));
        assert_eq!(max_ever, 4);
    }

    #[test]
    fn part_two_tracks_peaks_mid_run() {
        // Part Two, pinned verbatim: "the CPU also needs to know the highest
        // value held in any register during this process … For example, in
        // the above instructions, the highest value ever held was 10 (in
        // register c after the third instruction was evaluated)."
        assert_eq!(part_two(STATEMENT), Some(10));

        // a spikes to 10 then is driven back to 0: the final-largest is 0
        // but the ever-largest is 10.
        let src = "a inc 10 if x >= 0\na dec 10 if x >= 0\n";
        assert_eq!(part_one(src), Some(0));
        assert_eq!(part_two(src), Some(10));
        // All-negative runs: both answers fall back to the untouched 0.
        assert_eq!(part_one("a dec 3 if x >= 0"), Some(0));
        assert_eq!(part_two("a dec 3 if x >= 0"), Some(0));
    }

    #[test]
    fn parser_rejects_bad_lines() {
        for bad in [
            "",
            "   \n\t\n",
            "b inc 5",                          // too short
            "b inc 5 if a > 1 extra",           // too long
            "b fudge 5 if a > 1",               // bad verb
            "b inc 5e if a > 1",                // bad keyword slot
            "b inc 5 without a > 1",            // missing `if`
            "b inc 5 if a >< 1",                // unknown operator
            "b inc xx if a > 1",                // non-numeric amount
            "b inc 5 if a > yy",                // non-numeric value
            "b inc 99999999999999999999999 if a > 1", // amount overflow
            "b inc 5 if a > 99999999999999999999999", // value overflow
        ] {
            assert_eq!(part_one(bad), None, "should reject {bad:?}");
        }
        // ...but the same content terminated normally parses fine.
        assert_eq!(part_one("b inc 5 if a > 1\r\n"), Some(0));
        // Negative literals are legal both ways.
        assert_eq!(part_one("b inc -3 if a <= -2"), Some(0));
        assert_eq!(part_two("b inc -3 if a <= -2"), Some(0));
    }

    // Real served input: 1000 lines, 26 distinct registers ever modified.
    // First and last lines pinned verbatim; answers cross-checked against an
    // independent Node simulation over the same bytes.
    const REAL_FIRST: &str = "sdj dec 558 if r <= 8";
    const REAL_LAST: &str = "dtf inc 304 if nwg > -1974";

    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        let lines: Vec<&str> = txt.lines().collect();
        assert_eq!(lines.len(), 1000);
        assert_eq!(lines.first().copied(), Some(REAL_FIRST));
        assert_eq!(lines.last().copied(), Some(REAL_LAST));
        let prog = parse_program(&txt).expect("served input parses");
        assert_eq!(prog.len(), 1000);
        let (regs, max_ever) = execute(&prog);
        assert_eq!(regs.len(), 26);
        let max_final = regs.values().copied().max().unwrap().max(0);
        println!("final regs {} max-final {} max-ever {}", regs.len(), max_final, max_ever);
        assert_eq!(max_final, 3880);
        assert_eq!(max_ever, 5035);
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!(
                "Part A (largest value in any register after all instructions) : {}",
                a
            );
            println!(
                "Part B (largest value ever held in any register) : {}",
                b
            );
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}