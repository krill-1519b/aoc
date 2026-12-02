use std::env;
use std::fs;

/// Liters of eggnog that must be stored, fixed by the puzzle statement.
const TARGET_LITERS: u32 = 150;

/// Parse one container capacity per line.
fn parse_caps(input: &str) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        out.push(
            line.parse::<u32>()
                .map_err(|_| format!("non-numeric capacity in: {line}"))?,
        );
    }
    Ok(out)
}

/// Number of distinct subsets of `caps` whose capacities sum to exactly
/// `target`, bucketed by the size (number of containers) of each subset.
/// Container positions are distinct, so equal-sized containers count as
/// separate choices.
fn exact_split_counts(caps: &[u32], target: u32) -> Vec<u64> {
    let mut c: Vec<u64> = caps.iter().map(|&x| x as u64).collect();
    c.sort_unstable();
    let n = c.len();
    let mut suffix = vec![0u64; n + 1];
    for i in (0..n).rev() {
        suffix[i] = suffix[i + 1] + c[i];
    }
    let mut counts = vec![0u64; n + 1];

    fn rec(
        i: usize,
        k: usize,
        sum: u64,
        target: u64,
        c: &[u64],
        suffix: &[u64],
        counts: &mut [u64],
    ) {
        if sum > target || sum + suffix[i] < target {
            return;
        }
        if i == c.len() {
            if sum == target {
                counts[k] += 1;
            }
            return;
        }
        rec(i + 1, k + 1, sum + c[i], target, c, suffix, counts);
        rec(i + 1, k, sum, target, c, suffix, counts);
    }

    rec(0, 0, 0, u64::from(target), &c, &suffix, &mut counts);
    counts
}

/// Part One: how many combinations of containers exactly fit the eggnog.
fn part_one(caps: &[u32]) -> u64 {
    exact_split_counts(caps, TARGET_LITERS).iter().sum()
}

/// The size of the smallest subset summing exactly to `target`, paired with
/// how many subsets achieve that size.
fn fewest_fit(caps: &[u32], target: u32) -> Option<(usize, u64)> {
    exact_split_counts(caps, target).into_iter().enumerate().find(|(_, n)| *n > 0)
}

/// Part Two: the shipping department wants the spare-container question —
/// how many ways can the minimum-size fitting combination be reached?
fn part_two(caps: &[u32]) -> (usize, u64) {
    fewest_fit(caps, TARGET_LITERS).expect("some combination fits exactly")
}

fn load_input() -> String {
    for dir in [env::current_dir().unwrap(), env!("CARGO_MANIFEST_DIR").into()] {
        let p = dir.join("input.txt");
        if let Ok(text) = fs::read_to_string(p) {
            return text;
        }
    }
    panic!("input.txt not found");
}

fn main() {
    let caps = parse_caps(&load_input()).expect("input parses");
    let part_a = part_one(&caps);
    let (part_b_size, part_b_ways) = part_two(&caps);
    println!("Part A (combinations of containers exactly filling {TARGET_LITERS} L) : {part_a}");
    println!(
        "Part B (ways to fill the minimum of {part_b_size} containers with exactly {TARGET_LITERS} L) : {part_b_ways}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_one_capacity_per_line() {
        assert_eq!(parse_caps("33\n\n14\n"), Ok(vec![33, 14]));
        assert!(parse_caps("33\nfive\n").is_err());
    }

    // Part One worked example from the puzzle statement: containers 20, 15,
    // 10, 5, 5 filling 25 liters in exactly four ways —
    //   15 and 10
    //   20 and 5 (the first 5)
    //   20 and 5 (the second 5)
    //   15, 5, and 5
    #[test]
    fn statement_example_counts_four_twenty_five_liter_splits() {
        // Three two-container splits (15+10, 20+first 5, 20+second 5) and
        // one three-container split (15+5+5).
        let counts = exact_split_counts(&[20, 15, 10, 5, 5], 25);
        assert_eq!(counts, vec![0, 0, 3, 1, 0, 0]);
        assert_eq!(counts.iter().sum::<u64>(), 4);
    }

    #[test]
    fn empty_combination_only_fits_zero_target() {
        assert_eq!(exact_split_counts(&[20, 15, 10, 5, 5], 0), vec![1, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn unreachable_target_yields_no_splits() {
        assert_eq!(
            exact_split_counts(&[20, 15, 10, 5, 5], 99).iter().sum::<u64>(),
            0
        );
    }

    // Part Two worked example from the puzzle statement: the same five
    // containers filling 25 liters — "the minimum number of containers was
    // two. There were three ways to use that many containers, and so the
    // answer there would be 3."
    #[test]
    fn part_two_statement_example_answers_three() {
        assert_eq!(fewest_fit(&[20, 15, 10, 5, 5], 25), Some((2, 3)));
        assert_eq!(fewest_fit(&[20, 15, 10, 5, 5], 99), None);
    }
}