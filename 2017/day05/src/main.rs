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

/// Parse the raw input into a list of jump offsets.
/// Accepts both one-per-line (the served format) and whitespace-separated
/// layouts; rejects empty input, non-numeric tokens, and overflow.
fn parse_offsets(input: &str) -> Option<Vec<i64>> {
    let mut out = Vec::new();
    for tok in input.split_whitespace() {
        match tok.parse::<i64>() {
            Ok(v) => out.push(v),
            Err(_) => return None,
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Walk the maze following jumps from index 0 until an index lands outside
/// the list; every visited instruction's offset changes in place.
/// `bump` decides how that change looks for the just-used value (called
/// BEFORE the mutation, with the value as found). Returns the number of
/// steps taken.
fn walk(offsets: &[i64], bump: &dyn Fn(i64) -> i64) -> u64 {
    walk_with_trace(offsets, bump).0
}

/// Like `walk`, but also returns the offset list as left behind at exit.
fn walk_with_trace(
    offsets: &[i64],
    bump: &dyn Fn(i64) -> i64,
) -> (u64, Vec<i64>) {
    let mut v: Vec<i64> = offsets.to_vec();
    let mut pos = 0i64;
    let mut steps = 0u64;
    while (0..v.len() as i64).contains(&pos) {
        let jump = v[pos as usize];
        v[pos as usize] += bump(jump);
        pos += jump;
        steps += 1;
    }
    (steps, v)
}

pub fn part_one(input: &str) -> Option<u64> {
    parse_offsets(input).map(|v| walk(&v, &|_| 1))
}

/// Part Two rule: if the offset used was three or more it decreases by 1
/// afterwards; any smaller offset increases by 1.
pub fn part_two(input: &str) -> Option<u64> {
    parse_offsets(input).map(|v| walk(&v, &|j| if j >= 3 { -1 } else { 1 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Statement walkthrough, pinned verbatim: list `0 3 0 1 -3` (written on
    // five lines in the statement) reaches the exit in 5 steps, visiting
    // instructions 0 -> 0 -> 1 -> 4 -> 1 -> escape.
    #[test]
    fn statement_example_five_steps() {
        assert_eq!(part_one("0\n3\n0\n1\n-3\n"), Some(5));
        // Same values, one-line layout.
        assert_eq!(part_one("0 3 0 1 -3"), Some(5));
    }

    #[test]
    fn degenerate_walks() {
        // Single zero never moves; self-increments to 1 and escapes in step 2.
        assert_eq!(part_one("0"), Some(2));
        // Offsets that never leave: 1 1 bounces inside forever? No — it
        // terminates because increments change things. Keep only sane cases:
        // single negative jumps backward from index 0 immediately outside.
        assert_eq!(part_one("-1"), Some(1));
        // Growing ladder 1 2 3 ... : 1-> then modified... compute by hand:
        // [1,2,3] : step at 0 jump1 (0 becomes 2), at 1 jump2 (1 becomes 3),
        // at 3 escapes after 2 steps.
        assert_eq!(part_one("1\n2\n3"), Some(2));
    }

    #[test]
    fn parser_rejects_bad_input() {
        assert_eq!(part_one(""), None);
        assert_eq!(part_one("   \n\t\n "), None);
        assert_eq!(part_one("abc\n0"), None);
        assert_eq!(part_one("0\nx\n"), None);
        assert_eq!(part_one("99999999999999999999999999"), None);
    }

    // Part Two statement, pinned verbatim: "Using this rule with the above
    // example, the process now takes 10 steps, and the offset values after
    // finding the exit are left as 2 3 2 3 -1." Hand-walked to agree:
    // visits 0,0,1,4,1,3,4,2,2,3 then escapes at 5.
    #[test]
    fn part_two_statement_example_ten_steps_left_state() {
        assert_eq!(part_two("0\n3\n0\n1\n-3\n"), Some(10));
        let (_, left) = walk_with_trace(
            &vec![0, 3, 0, 1, -3],
            &|j| if j >= 3 { -1 } else { 1 },
        );
        assert_eq!(left, vec![2, 3, 2, 3, -1]);
    }

    #[test]
    fn part_two_rule_boundaries() {
        // Offset exactly 3 decrements: [3] -> jump 3 escapes in one step,
        // leaving 2 behind.
        assert_eq!(part_two("3"), Some(1));
        // Offsets below 3 behave like Part One: same input, both rules only
        // diverge once a used offset reaches 3; here none ever does, so
        // part_two must equal part_one.
        assert_eq!(part_two("-1"), part_one("-1"));
        assert_eq!(part_two("0 0 0 0"), part_one("0 0 0 0"));
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!("Part A (steps to exit, +1 rule) : {}", a);
            println!("Part B (steps to exit, +-1 rule) : {}", b);
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}