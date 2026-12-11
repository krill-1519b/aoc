use std::collections::{HashMap, HashSet};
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

/// One rule: given (state, value-under-cursor), what the head does in a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rule {
    write: u8,   // 0 or 1 written at the current slot
    dir: i64,    // +1 right, -1 left
    next: char,  // state to continue with
}

/// A parsed Turing machine blueprint.
#[derive(Clone, Debug)]
struct Machine {
    start: char,
    steps: u64,
    /// rule keyed by (state, value)
    rules: HashMap<(char, u8), Rule>,
}

/// Pull the single-letter state identifier out of a fragment like "A.", "A:",
/// or " B" — the first alphabetic character.
fn state_of(s: &str) -> Option<char> {
    s.chars().find(|c| c.is_ascii_alphabetic())
}

/// Parse the blueprint. Blank lines are skipped; any line that is not one of
/// the recognised forms, or a blueprint whose states do not each carry exactly
/// two rules (one per cursor value), yields `None`.
#[allow(unused_assignments)] // wr/dir/nx are stashed across a rule's three lines
fn parse(input: &str) -> Option<Machine> {
    let mut start: Option<char> = None;
    let mut steps: Option<u64> = None;
    let mut rules: HashMap<(char, u8), Rule> = HashMap::new();
    let mut cur_state: char = '\0';
    let mut cur_val: u8 = 0;
    let mut wr: Option<u8> = None;
    let mut dir: Option<i64> = None;
    let mut nx: Option<char> = None;

    for raw in input.lines() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(rest) = t.strip_prefix("Begin in state ") {
            start = Some(state_of(rest)?);
        } else if t.starts_with("Perform a diagnostic checksum after") {
            let numtok = t
                .split_whitespace()
                .find(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit()))?;
            steps = Some(numtok.parse().ok()?);
        } else if let Some(rest) = t.strip_prefix("In state ") {
            cur_state = state_of(rest)?;
        } else if t.starts_with("If the current value is") {
            let tok = t.split_whitespace().next_back()?; // "0:" or "1:"
            cur_val = tok.trim_end_matches(':').parse::<u8>().ok()?;
        } else if let Some(rest) = t.strip_prefix("- Write the value") {
            let d = rest.chars().find(|c| c.is_ascii_digit())?;
            wr = Some(d.to_digit(10)? as u8);
        } else if t.starts_with("- Move one slot to the right") {
            dir = Some(1);
        } else if t.starts_with("- Move one slot to the left") {
            dir = Some(-1);
        } else if let Some(rest) = t.strip_prefix("- Continue with state") {
            nx = Some(state_of(rest)?);
            // All three fields present => close out this rule.
            let w = wr?;
            let d = dir?;
            let n = nx?;
            rules.insert((cur_state, cur_val), Rule { write: w, dir: d, next: n });
            wr = None;
            dir = None;
            nx = None;
        } else {
            return None; // unrecognised line
        }
    }

    let start = start?;
    let steps = steps?;
    if rules.is_empty() {
        return None;
    }
    // Every state that appears must carry exactly one rule per cursor value.
    let mut per_state: HashMap<char, usize> = HashMap::new();
    for &(st, _) in rules.keys() {
        *per_state.entry(st).or_insert(0) += 1;
    }
    if per_state.values().any(|&c| c != 2) {
        return None;
    }
    Some(Machine { start, steps, rules })
}

/// Run the machine for `m.steps` steps on an otherwise-infinite zero tape and
/// return the diagnostic checksum: how many slots hold a 1 when it pauses.
fn diagnostic_checksum(m: &Machine) -> Option<i64> {
    let mut ones: HashSet<i64> = HashSet::new(); // positions currently holding 1
    let mut pos: i64 = 0;
    let mut state = m.start;
    for _ in 0..m.steps {
        let v = if ones.contains(&pos) { 1 } else { 0 };
        let r = *m.rules.get(&(state, v))?;
        if r.write == 1 {
            ones.insert(pos);
        } else {
            ones.remove(&pos);
        }
        pos += r.dir;
        state = r.next;
    }
    Some(ones.len() as i64)
}

/// Part One: the diagnostic checksum produced by the served blueprint.
pub fn part_one(input: &str) -> Option<i64> {
    let m = parse(input)?;
    diagnostic_checksum(&m)
}

fn main() {
    let txt = load_input();
    match part_one(&txt) {
        Some(n) => println!("Part A (diagnostic checksum) : {n}"),
        None => eprintln!("Part A: could not parse the blueprint"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's worked example, verbatim. Diagnostic checksum = 3.
    const EXAMPLE: &str = "\
Begin in state A.
Perform a diagnostic checksum after 6 steps.

In state A:
  If the current value is 0:
    - Write the value 1.
    - Move one slot to the right.
    - Continue with state B.
  If the current value is 1:
    - Write the value 0.
    - Move one slot to the left.
    - Continue with state B.

In state B:
  If the current value is 0:
    - Write the value 1.
    - Move one slot to the left.
    - Continue with state A.
  If the current value is 1:
    - Write the value 1.
    - Move one slot to the right.
    - Continue with state A.
";

    #[test]
    fn example_checksum_is_3() {
        assert_eq!(part_one(EXAMPLE), Some(3));
    }

    /// The example parsed cleanly: start A, 6 steps, 2 states x 2 rules.
    #[test]
    fn example_parses() {
        let m = parse(EXAMPLE).unwrap();
        assert_eq!(m.start, 'A');
        assert_eq!(m.steps, 6);
        assert_eq!(m.rules.len(), 4);
    }

    /// Parser rejections: junk, missing pieces, half-specified states.
    #[test]
    fn parser_rejects_bad_blueprints() {
        // State A carries only its value-0 rule (value-1 block absent).
        let half_state = "Begin in state A.\n\
            Perform a diagnostic checksum after 6 steps.\n\
            In state A:\n\
            If the current value is 0:\n\
            - Write the value 1.\n\
            - Move one slot to the right.\n\
            - Continue with state B.";
        for bad in [
            "",
            "\n\n",
            "Begin in state A.", // no steps, no rules
            "Perform a diagnostic checksum after 6 steps.", // no begin/rules
            "Begin in state A.\nPerform a diagnostic checksum after x steps.",
            half_state,
            "garbage line\nBegin in state A.",
        ] {
            assert!(parse(bad).is_none(), "should reject {:?}", &bad[..bad.len().min(40)]);
        }
    }

    /// Served blueprint shape anchors.
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        let m = parse(&txt).expect("served blueprint parses");
        assert_eq!(m.start, 'A');
        assert_eq!(m.steps, 12_317_297);
        assert_eq!(m.rules.len(), 12, "6 states x 2 values");
    }
}