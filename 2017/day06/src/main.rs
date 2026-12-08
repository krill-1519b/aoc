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

/// Parse the raw input into per-bank block counts. Accepts any
/// whitespace-separated layout (the served format is one line of
/// tab-separated values); rejects empty input, non-numeric tokens, and
/// overflow.
fn parse_banks(input: &str) -> Option<Vec<u64>> {
    let mut out = Vec::new();
    for tok in input.split_whitespace() {
        match tok.parse::<u64>() {
            Ok(v) => out.push(v),
            Err(_) => return None,
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Index of the bank holding the most blocks; ties won by the lowest index.
fn choose(banks: &[u64]) -> usize {
    let (mut best, mut idx) = (banks[0], 0);
    for (i, &v) in banks.iter().enumerate() {
        if v > best {
            best = v;
            idx = i;
        }
    }
    idx
}

/// One redistribution cycle: take all blocks from the chosen bank, then walk
/// forward one bank at a time inserting one block each, wrapping around past
/// the last bank back to the first.
fn redistribute_once(banks: &mut [u64]) {
    let i = choose(banks);
    let n = banks[i];
    banks[i] = 0;
    for k in 1..=n {
        banks[(i + k as usize) % banks.len()] += 1;
    }
}

/// Run cycles from `banks` until a configuration is produced that has been
/// seen before. Returns `(cycles until first repeat, loop length)` — the
/// second value being how many redistributions happen between the first
/// occurrence of the repeated state and the repetition itself.
fn run(banks: &[u64]) -> (u64, u64) {
    let mut v = banks.to_vec();
    let mut seen: HashMap<Vec<u64>, u64> = HashMap::new();
    let mut step = 0u64;
    loop {
        match seen.get(&v) {
            Some(&first) => return (step, step - first),
            None => {
                seen.insert(v.clone(), step);
                redistribute_once(&mut v);
                step += 1;
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    parse_banks(input).map(|v| run(&v).0)
}

pub fn part_two(input: &str) -> Option<u64> {
    parse_banks(input).map(|v| run(&v).1)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Statement example, pinned verbatim: banks start `0 2 7 0`; the third
    // bank is chosen and its 7 blocks spread so "the fourth, first, and
    // second banks get two blocks each, and the third bank gets one back"
    // -> `2 4 1 2`. Next the second bank's four go out one each -> `3 1 2 3`.
    // Tie between first and fourth (both three): "the first bank wins the
    // tie" -> `0 2 3 4`. Fourth bank's four go one each -> `1 3 4 1`. Third
    // bank again -> `2 4 1 2`, already seen: "the infinite loop is detected
    // after the fifth block redistribution cycle" -> Part One 5.
    //
    // Part Two, pinned verbatim: "starting from a state that has already
    // been seen, how many block redistribution cycles must be performed
    // before that same state is seen again?" and "In the example above,
    // 2 4 1 2 is seen again after four cycles, and so the answer in that
    // example would be 4" -> loop length = (cycle of repeat) - (cycle where
    // the state first appeared) = 5 - 1 = 4.
    #[test]
    fn statement_example_walkthrough_and_answers() {
        assert_eq!(part_one("0\n2\n7\n0\n"), Some(5));
        assert_eq!(part_two("0\n2\n7\n0\n"), Some(4));
        // Same values in the flat layout: identical answers.
        assert_eq!(part_one("0 2 7 0"), Some(5));
        assert_eq!(part_two("0 2 7 0"), Some(4));

        // Pin every configured intermediate from the bullets above.
        let mut b = vec![0, 2, 7, 0];
        for expected in [
            [2u64, 4, 1, 2],
            [3, 1, 2, 3],
            [0, 2, 3, 4],
            [1, 3, 4, 1],
            [2, 4, 1, 2],
        ] {
            redistribute_once(&mut b);
            assert_eq!(b.as_slice(), &expected[..]);
        }
    }

    #[test]
    fn tie_goes_to_lowest_index() {
        assert_eq!(choose(&[1, 3, 1, 3]), 1);
        assert_eq!(choose(&[5]), 0);
        assert_eq!(choose(&[0, 2, 7, 0]), 2);
    }

    #[test]
    fn degenerate_banks() {
        // A bank never sheds blocks: same configuration forever, so the
        // repeat is detected exactly one cycle later.
        assert_eq!(part_one("5"), Some(1));
        assert_eq!(part_two("5"), Some(1));
        // All-zero banks: redistribution is a no-op, same one-cycle loop.
        assert_eq!(part_one("0 0 0"), Some(1));
        assert_eq!(part_two("0 0 0"), Some(1));
    }

    #[test]
    fn parser_rejects_bad_input() {
        assert_eq!(part_one(""), None);
        assert_eq!(part_one("   \n\t\n "), None);
        assert_eq!(part_one("abc\n0"), None);
        assert_eq!(part_one("0\nx\n"), None);
        assert_eq!(part_one("-1"), None);
        assert_eq!(part_one("99999999999999999999999"), None);
    }

    // Real served input: 16 tab-separated bank counts summing to 112 blocks
    // (4 1 15 12 0 9 9 5 5 8 7 3 14 5 12 3). Answers cross-checked against an
    // independent Node simulation over the same bytes.
    const REAL_INPUT: &str = "4\t1\t15\t12\t0\t9\t9\t5\t5\t8\t7\t3\t14\t5\t12\t3\n";

    #[test]
    fn real_input_anchors() {
        let v = parse_banks(REAL_INPUT).expect("served input parses");
        assert_eq!(v.len(), 16);
        assert_eq!(v.iter().sum::<u64>(), 112);
        assert_eq!(part_one(REAL_INPUT), Some(6681));
        assert_eq!(part_two(REAL_INPUT), Some(2392));
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!(
                "Part A (cycles before first repeated configuration) : {}",
                a
            );
            println!(
                "Part B (cycles between first occurrence and repeat) : {}",
                b
            );
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}