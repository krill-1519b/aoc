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

/// All three constants named verbatim in the puzzle statement:
///   "generator A uses 16807", "generator B uses 48271", and the shared
///   modulus 2147483647.
pub const FACTOR_A: u64 = 16807;
pub const FACTOR_B: u64 = 48271;
pub const MODULUS: u64 = 2_147_483_647;
/// "the judge would like to consider 40 million pairs".
pub const PAIRS_PART_ONE: u64 = 40_000_000;

/// Parsed starting values, one line each, exactly shaped like
/// `Generator A starts with <n>` / `Generator B starts with <m>`.
/// Framing whitespace around lines/values is allowed; anything else —
/// swapped labels, missing lines, non-digits, negatives, overflow, extra
/// tokens — yields None.
#[derive(Debug, PartialEq)]
pub struct SeededDuel {
    pub a: u64,
    pub b: u64,
}

pub fn parse_seeds(input: &str) -> Option<SeededDuel> {
    let lines: Vec<&str> = input.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    if lines.len() != 2 {
        return None;
    }
    let parse_line = |line: &str, label: char| -> Option<u64> {
        let prefix = format!("Generator {label} starts with ");
        let rest = line.strip_prefix(&prefix)?;
        let r = rest.trim();
        if r.is_empty() || !r.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        r.parse().ok()
    };
    Some(SeededDuel {
        a: parse_line(lines[0], 'A')?,
        b: parse_line(lines[1], 'B')?,
    })
}

/// One LCG step: previous value times the factor, kept remainder modulo
/// the shared modulus. Product stays under ~1.04e14, comfortably exact in
/// u64 (and even float64 — the independent reference relies on that).
pub fn next_value(prev: u64, factor: u64) -> u64 {
    prev.wrapping_mul(factor) % MODULUS
}

/// Judge duel: advance both generators together; optionally skip produced
/// values that are not divisible by `div_a`/`div_b` (part two adds those
/// filters). The filters apply INDEPENDENTLY per generator — "Each generator
/// functions completely independently: they both go through values entirely
/// on their own, only occasionally handing an acceptable value to the judge"
/// — so each side keeps stepping alone until its own value qualifies, and the
/// sides' first qualifying values form pair 1, and so on. Compare the lowest
/// 16 bits of each accepted pair and count matches over exactly `pairs`
/// accepted pairs.
pub fn judge_duel(
    seeds: &SeededDuel,
    pairs: u64,
    div_a: Option<u64>,
    div_b: Option<u64>,
) -> u64 {
    /// Step this generator's own sequence until its value meets `div`.
    fn step_until_accepted(cur: &mut u64, factor: u64, div: Option<u64>) {
        loop {
            *cur = next_value(*cur, factor);
            if div.is_none_or(|d| *cur % d == 0) {
                return;
            }
        }
    }
    let (mut va, mut vb) = (seeds.a, seeds.b);
    let mut accepted = 0u64;
    let mut matches = 0u64;
    while accepted < pairs {
        step_until_accepted(&mut va, FACTOR_A, div_a);
        step_until_accepted(&mut vb, FACTOR_B, div_b);
        if (va & 0xFFFF) == (vb & 0xFFFF) {
            matches += 1;
        }
        accepted += 1;
    }
    matches
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(judge_duel(&parse_seeds(input)?, PAIRS_PART_ONE, None, None))
}

/// Part-two rules, named verbatim in the statement: "Generator A looks for
/// values that are multiples of 4 . Generator B looks for values that are
/// multiples of 8 ." and "it is now only willing to consider 5 million
/// pairs".
pub const DIVISOR_A: u64 = 4;
pub const DIVISOR_B: u64 = 8;
pub const PAIRS_PART_TWO: u64 = 5_000_000;

pub fn part_two(input: &str) -> Option<u64> {
    Some(judge_duel(
        &parse_seeds(input)?,
        PAIRS_PART_TWO,
        Some(DIVISOR_A),
        Some(DIVISOR_B),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement example, every pin verbatim from the live page: starting
    /// values 65 and 8921, factors 16807/48271, modulus 2147483647.
    /// "Then, the first five pairs of generated values are:"
    /// --Gen. A--      --Gen. B--
    ///    1092455     430625591
    ///  1181022009   1233683848
    ///   245556042   1431495498
    ///  1744312007    137874439
    ///  1352636452    285222916
    /// "the lowest (here, rightmost) 16 bits of the third value match:
    /// 1110001101001010. Because of this one match, after processing
    /// these five pairs, the judge would have added only 1 to its total."
    /// "(In the example above, the judge would eventually find a total of
    /// 588 pairs that match in their lowest 16 bits.)"
    #[test]
    fn statement_example_walk() {
        assert_eq!(FACTORS_check(), (FACTOR_A, FACTOR_B, MODULUS));
        let seeds = SeededDuel { a: 65, b: 8921 };
        let (mut va, mut vb) = (seeds.a, seeds.b);
        let mut got_a = Vec::new();
        let mut got_b = Vec::new();
        for _ in 0..5 {
            va = next_value(va, FACTOR_A);
            vb = next_value(vb, FACTOR_B);
            got_a.push(va);
            got_b.push(vb);
        }
        assert_eq!(got_a, vec![
            1092455u64, 1181022009, 245556042, 1744312007, 1352636452
        ]);
        assert_eq!(got_b, vec![
            430625591u64, 1233683848, 1431495498, 137874439, 285222916
        ]);
        // Only the third pair's low 16 bits agree.
        let low: Vec<[u16; 2]> = (0..5)
            .map(|i| [(got_a[i] & 0xFFFF) as u16, (got_b[i] & 0xFFFF) as u16])
            .collect();
        assert_eq!(low[2][0], 0b1110001101001010);
        assert_eq!(low[2][0], low[2][1]);
        for i in [0usize, 1, 3, 4] {
            assert_ne!(low[i][0], low[i][1], "pair {i} must not match");
        }
        assert_eq!(judge_duel(&seeds, 5, None, None), 1);
    }

    fn FACTORS_check() -> (u64, u64, u64) {
        // Pins the three constants themselves, straight from the text.
        (16807, 48271, 2147483647)
    }

    #[test]
    fn statement_example_full_judgement() {
        // Slow-on-purpose test: the complete 40-million-pair verdict for
        // the example key pair, the number the statement itself prints.
        assert_eq!(
            part_one("\n Generator A starts with 65\nGenerator B starts with 8921 \n"),
            Some(588)
        );
    }

    #[test]
    fn parser_rejects_bad_inputs() {
        for bad in [
            "",
            "\n  \t\n",
            "Generator A starts with 65",              // missing B line
            "Generator B starts with 8921\nGenerator A starts with 65", // swapped
            "Generator A starts with 65\nGenerator A starts with 1",    // label
            "Generator A start with 65\nGenerator B starts with 1",     // verb
            "Generator A begins with 65\nGenerator B starts with 1",
            "Generator A starts with\nGenerator B starts with 1",       // blank
            "Generator A starts with -65\nGenerator B starts with 1",   // sign
            "Generator A starts with 6x\nGenerator B starts with 1",    // junk
            "Generator A starts with 65 extra\nGenerator B starts with 1",
            "Generator A starts with 999999999999999999999\nGenerator B starts with 1",
        ] {
            assert_eq!(parse_seeds(bad), None, "should reject {bad:?}");
            assert_eq!(part_one(bad), None);
        }
        assert_eq!(
            parse_seeds("Generator A starts with 634\nGenerator B starts with 301\n"),
            Some(SeededDuel { a: 634, b: 301 })
        );
    }

    /// Real served input, pinned against the same bytes: 56 raw bytes with
    /// a single trailing newline, starting values 634 and 301. Answer
    /// cross-checked against an independent Node implementation over the
    /// same seeds (which reproduces every statement figure, including the
    /// example key's full 588 verdict).
    #[test]
    fn real_input_shape_and_part_one() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 56);
        assert_eq!(txt, "Generator A starts with 634\nGenerator B starts with 301\n");
        assert_eq!(part_one(&txt), Some(573));
    }

    /// Filters must be applied independently per generator, not in lockstep
    /// over raw steps. With seeds (65, 8921) the raw value 1352636452 is A's
    /// FIFTH step but its first multiple of 4; B's second raw step
    /// 1233683848 is already a multiple of 8. Any implementation that drops
    /// A's qualifying value whenever B's concurrent value fails must yield
    /// the wrong pair sequence here.
    #[test]
    fn filters_apply_independently_not_lockstep() {
        // The first five ACCEPTED pairs under the statement's independence
        // rule are exactly its table. Reproduce the acceptance sequence with
        // the documented per-generator rule and confirm the solver agrees on
        // what the judge would have seen as its first five comparisons (none
        // matching).
        const ACCEPTED_A: [u64; 5] = [
            1352636452, 1992081072, 530830436, 1980017072, 740335192,
        ];
        const ACCEPTED_B: [u64; 5] = [
            1233683848, 862516352, 1159784568, 1616057672, 412269392,
        ];
        let (mut va, mut vb) = (65u64, 8921u64);
        for i in 0..5 {
            loop {
                va = next_value(va, FACTOR_A);
                if va % DIVISOR_A == 0 {
                    break;
                }
            }
            loop {
                vb = next_value(vb, FACTOR_B);
                if vb % DIVISOR_B == 0 {
                    break;
                }
            }
            assert_eq!(va, ACCEPTED_A[i], "accepted A value #{i}");
            assert_eq!(vb, ACCEPTED_B[i], "accepted B value #{i}");
            assert_ne!(va & 0xFFFF, vb & 0xFFFF, "pair {i} must not match");
        }
        assert_eq!(
            judge_duel(&SeededDuel { a: 65, b: 8921 }, 5, Some(DIVISOR_A), Some(DIVISOR_B)),
            0,
            "first five filtered pairs contain no low-16-bit match"
        );
    }

    /// Statement example, Part Two pins verbatim from the live page: with
    /// seeds (65, 8921), "it's not until the 1056th pair that the judge
    /// finds the first match: --Gen. A-- 1023762912 / --Gen. B-- 896885216"
    /// with binary rows 00111101000001010110000111100000 /
    /// 00110101011101010110000111100000 (both taken from the statement's
    /// pre-block verbatim, low-16 suffixes identical: 0110000111100000). And "(Using the values from the
    /// example above, after five million pairs, the judge would eventually
    /// find a total of 309 pairs that match in their lowest 16 bits.)"
    #[test]
    fn statement_example_part_two_walk_and_full_judgement() {
        const EXPECT_FIRST_MATCH: u64 = 1_056;
        const MATCH_A: u64 = 1_023_762_912;
        const MATCH_B: u64 = 896_885_216;
        let (mut va, mut vb) = (65u64, 8921u64);
        let mut first_match = None;
        for i in 1..=EXPECT_FIRST_MATCH + 1 {
            loop {
                va = next_value(va, FACTOR_A);
                if va % DIVISOR_A == 0 {
                    break;
                }
            }
            loop {
                vb = next_value(vb, FACTOR_B);
                if vb % DIVISOR_B == 0 {
                    break;
                }
            }
            if (va & 0xFFFF) == (vb & 0xFFFF) {
                first_match = Some((i, va, vb));
                break;
            }
        }
        assert_eq!(
            first_match,
            Some((EXPECT_FIRST_MATCH, MATCH_A, MATCH_B)),
            "the 1056th pair is the first filtered match"
        );
        assert_eq!(format!("{:032b}", MATCH_A), "00111101000001010110000111100000");
        assert_eq!(format!("{:032b}", MATCH_B), "00110101011101010110000111100000");
        // Slow-on-purpose test: the complete 5-million-pair verdict for the
        // example key pair, the number the statement itself prints.
        assert_eq!(
            part_two("Generator A starts with 65\nGenerator B starts with 8921\n"),
            Some(309)
        );
    }

    /// The one place independence actually bites: under lockstep raw stepping
    /// (advance both once per iteration, skip the pair if EITHER value is not
    /// acceptable) A's fifth RAW value 1352636452 lands while B sits on its
    /// fifth RAW value 285222916 (not a multiple of 8), so the whole pair is
    /// dropped even though A's value qualifies; only independent stepping
    /// produces the statement's table, where A's first accepted value pairs
    /// with B's SECOND raw value 1233683848.
    #[test]
    fn lockstep_drop_would_break_the_statement_table() {
        // Simulate the buggy lockstep policy and show it cannot reproduce the
        // statement's first accepted pair within five raw steps.
        let (mut va, mut vb) = (65u64, 8921u64);
        for _ in 0..5 {
            va = next_value(va, FACTOR_A);
            vb = next_value(vb, FACTOR_B);
            if va % DIVISOR_A == 0 && vb % DIVISOR_B == 0 {
                panic!("lockstep policy produced a pair within 5 raw steps — premise false");
            }
        }
        // After five RAW locksteps A is at 1352636452 — its FIRST qualifying
        // value — while B sits at 285222916, which no filtered pair in the
        // statement uses; B's first accepted value is instead its second RAW
        // value, 1233683848.
        assert_eq!(va, 1_352_636_452);
        assert_eq!(vb, 285_222_916);
        assert_ne!(vb % DIVISOR_B, 0, "B's fifth raw value must fail the filter");
    }
}

fn main() {
    let input = load_input();
    match part_one(&input) {
        Some(a) => {
            println!("Part A (matching lowest 16 bits over 40 million pairs) : {}", a);
        }
        None => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
    match part_two(&input) {
        Some(b) => {
            println!("Part B (matching lowest 16 bits over 5 million filtered pairs) : {}", b);
        }
        None => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}