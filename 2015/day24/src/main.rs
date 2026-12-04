//! Day 24: It Hangs There!
//!
//! Re-derived from the live statement: every package must go into one of
//! three groups that all weigh exactly the same ("Only when all three groups
//! weigh exactly the same amount will the sleigh be able to fly"), and among
//! every such splitting the passenger compartment wins on (1) as few packages
//! as possible, then (2) the smallest "quantum entanglement" — the product of
//! the group's weights ("Had there been two configurations with only two
//! packages in the first group, the one with the smaller quantum entanglement
//! would be chosen"). Day 24 is a single-answer day: the page carries exactly
//! one answer box and no part two, so only Part A is solved and submitted.
//!
//! Worked example printed in the statement: ten packages weighing 1 through 5
//! and 7 through 11 (total 60, hence each group weighs 20). Some larger groups
//! are listed (among them `10 9 1`, entanglement 90), but "the configuration
//! with only two packages, `11 9`, in the passenger compartment gives Santa
//! the most legroom and wins", so "the quantum entanglement for the ideal
//! configuration is therefore 99".

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Quantum entanglement of the passenger group in the ideal three-way
/// equal-weight packing of the raw puzzle input.
fn solve(input: &str) -> Result<u64, String> {
    let mut weights = Vec::new();
    for token in input.split_whitespace() {
        let w = token
            .parse::<u64>()
            .map_err(|err| format!("weight {token:?} is not a positive integer: {err}"))?;
        if w == 0 {
            return Err(format!("every package must weigh more than zero, got {w}"));
        }
        weights.push(w);
    }
    if weights.len() < 3 {
        return Err(format!("need at least three packages, got {}", weights.len()));
    }
    let total: u64 = weights.iter().sum();
    if total % 3 != 0 {
        return Err(format!(
            "total weight {total} cannot be split into three equal groups"
        ));
    }
    let target = total / 3;

    // Heaviest first, so the per-group caps and the "still reachable" prunes
    // below bite as early as possible while walking the tree.
    weights.sort_unstable_by(|a, b| b.cmp(a));
    let n = weights.len();
    let mut suffix = vec![0u64; n + 1];
    for i in (0..n).rev() {
        suffix[i] = suffix[i + 1]
            .checked_add(weights[i])
            .unwrap_or(u64::MAX);
    }

    // Phase one: the smallest passenger-group size that admits a complete
    // three-way split. Monotone in the cap, so a linear sweep from one upward
    // stops at the optimum.
    let min_count = (1..=n)
        .find(|&cap| can_split(0, 0, 0, 0, 0, cap, &weights, &suffix, target))
        .ok_or_else(|| "no equal three-way splitting found (should be impossible)".to_owned())?;

    // Phase two: the smallest product among passenger groups of exactly that
    // size that still leave the rest splittable.
    let mut best = u64::MAX;
    search_product(0, 0, 0, 0, 0, 1, min_count, &weights, &suffix, target, &mut best);
    Ok(best)
}

/// Cheap viability test for a partially built splitting: all three groups
/// stay within `target`, the passenger budget is not exhausted, and every
/// group left short can still be topped up with what remains. The mass
/// invariant `s1 + s2 + s3 + rest == 3 * target` makes the top-up check for
/// group one follow from the other two plus the caps.
fn feasible(
    i: usize,
    s1: u64,
    s2: u64,
    s3: u64,
    used1: usize,
    cap: usize,
    w: &[u64],
    suffix: &[u64],
    target: u64,
) -> bool {
    if s1 > target || s2 > target || s3 > target || used1 > cap {
        return false;
    }
    let rest = suffix[i];
    if s2.saturating_add(rest) < target || s3.saturating_add(rest) < target {
        return false;
    }
    // Even taking the heaviest `cap - used1` remaining packages cannot bring
    // group one up to `target` -> dead branch.
    let slots = cap - used1;
    let mut gain = 0u64;
    for k in i..w.len() {
        gain = gain.saturating_add(w[k]);
        if k - i + 1 >= slots {
            break;
        }
    }
    s1.saturating_add(gain) >= target
}

/// Whether the packages from index `i` onward can finish a three-way split of
/// exactly `target` each, with at most `cap` packages ever in group one.
/// Groups two and three are physically interchangeable ("either side"), so
/// two bookkeeping rules quotient out mirrored labelings without losing any
/// distinct physical arrangement: never place a package in group three while
/// groups two and three tie (its mirror image is the group-two branch), and
/// never place the very first package in group three at all.
fn can_split(
    i: usize,
    s1: u64,
    s2: u64,
    s3: u64,
    used1: usize,
    cap: usize,
    w: &[u64],
    suffix: &[u64],
    target: u64,
) -> bool {
    if !feasible(i, s1, s2, s3, used1, cap, w, suffix, target) {
        return false;
    }
    if i == w.len() {
        // By the invariant s2 and s3 land on target whenever s1 does.
        return s1 == target;
    }
    let v = w[i];
    let skip_group3_first = i == 0;
    if s2 + v <= target && can_split(i + 1, s1, s2 + v, s3, used1, cap, w, suffix, target) {
        return true;
    }
    if s2 != s3
        && s3 + v <= target
        && !skip_group3_first
        && can_split(i + 1, s1, s2, s3 + v, used1, cap, w, suffix, target)
    {
        return true;
    }
    if used1 < cap
        && s1 + v <= target
        && can_split(i + 1, s1 + v, s2, s3, used1 + 1, cap, w, suffix, target)
    {
        return true;
    }
    false
}

/// Exhaustive search over passenger groups of exactly `cap` packages that
/// leave the remainder splittable; updates `best` in place with the minimum
/// product found. The heavy-first walk multiplies `p1` by large factors first,
/// so the frozen-product cutoff fires early.
fn search_product(
    i: usize,
    s1: u64,
    s2: u64,
    s3: u64,
    used1: usize,
    p1: u64,
    cap: usize,
    w: &[u64],
    suffix: &[u64],
    target: u64,
    best: &mut u64,
) {
    if !feasible(i, s1, s2, s3, used1, cap, w, suffix, target) {
        return;
    }
    if i == w.len() {
        if s1 == target {
            *best = (*best).min(p1);
        }
        return;
    }
    if p1 >= *best {
        // Passenger-group weights are integral and positive, so every
        // completion multiplies `p1` by at least 1: nothing further down this
        // branch can beat `best`, whether or not the budget is spent.
        return;
    }
    let v = w[i];
    let skip_group3_first = i == 0;
    if s2 + v <= target {
        search_product(i + 1, s1, s2 + v, s3, used1, p1, cap, w, suffix, target, best);
    }
    if s2 != s3 && s3 + v <= target && !skip_group3_first {
        search_product(i + 1, s1, s2, s3 + v, used1, p1, cap, w, suffix, target, best);
    }
    if used1 < cap && s1 + v <= target {
        search_product(i + 1, s1 + v, s2, s3, used1 + 1, p1 * v, cap, w, suffix, target, best);
    }
}

fn load_input() -> String {
    let candidates = [
        PathBuf::from("input.txt"),
        env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .map(|dir| dir.join("input.txt"))
            .unwrap_or_default(),
    ];
    for path in &candidates {
        if let Ok(text) = fs::read_to_string(path) {
            return text;
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    let entanglement = match solve(&input) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    println!("Part A (quantum entanglement of the ideal passenger group) : {entanglement}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked example printed in the live statement: ten packages with
    /// weights 1 through 5 and 7 through 11. Smaller-entanglement groups such
    /// as `10 9 1` (90) carry three packages and lose on count; the winning
    /// passenger group is the pair `11 9`, hence 99.
    #[test]
    fn statement_example_ten_packages() {
        let input = "1\n2\n3\n4\n5\n7\n8\n9\n10\n11";
        assert_eq!(solve(input).unwrap(), 99);
    }

    /// Degenerate sanity case: nine unit packages split three ways, one
    /// package per group, product 1.
    #[test]
    fn nine_unit_packages() {
        let input = "1\n1\n1\n1\n1\n1\n1\n1\n1";
        assert_eq!(solve(input).unwrap(), 1);
    }
}