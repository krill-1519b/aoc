//! Day 24: It Hangs in the Balance!
//!
//! Re-derived from the live statement: every package must go into one of
//! three groups that all weigh exactly the same ("Only when all three groups
//! weigh exactly the same amount will the sleigh be able to fly"), and among
//! every such splitting the passenger compartment wins on (1) as few packages
//! as possible, then (2) the smallest "quantum entanglement" — the product of
//! the group's weights. Worked example: ten packages weighing 1 through 5 and
//! 7 through 11 (total 60, hence each group weighs 20); the winning passenger
//! group is the pair `11 9`, so "the quantum entanglement for the ideal
//! configuration is therefore 99".
//!
//! Part Two (also from the live statement): "I forgot the trunk" — balance
//! the sleigh again, but this time separating the packages into **four**
//! groups of equal weight, same passenger rules. For the same ten-package
//! example (each group then weighs 15), the three two-package winners are
//! `11 4`, `10 5`, and `8 7`; "`11 4` has the lowest quantum entanglement,
//! and so it is selected" — hence 44.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Maximum number of interchangeable container groups the kernel supports
/// (3 groups total -> 2 companions, 4 groups total -> 3 companions).
const MAX_COMPANIONS: usize = 3;

fn parse_weights(input: &str) -> Result<Vec<u64>, String> {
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
    Ok(weights)
}

/// Quantum entanglement of the passenger group in the ideal equal-weight
/// packing of the given packages into `groups` groups (3 or 4).
fn solve_groups(weights_raw: &[u64], groups: usize) -> Result<u64, String> {
    if groups < 2 || groups - 1 > MAX_COMPANIONS {
        return Err(format!("{groups} groups are outside the supported range"));
    }
    if weights_raw.len() < groups {
        return Err(format!(
            "need at least {groups} packages, got {}",
            weights_raw.len()
        ));
    }
    let total: u64 = weights_raw.iter().sum();
    let groups_u = groups as u64;
    if total % groups_u != 0 {
        return Err(format!(
            "total weight {total} cannot be split into {groups} equal groups"
        ));
    }
    let target = total / groups_u;
    let companions = groups - 1;

    // Heaviest first, so the per-group caps and the "still reachable" prunes
    // below bite as early as possible while walking the tree.
    let mut weights = weights_raw.to_vec();
    weights.sort_unstable_by(|a, b| b.cmp(a));
    let n = weights.len();
    let mut suffix = vec![0u64; n + 1];
    for i in (0..n).rev() {
        suffix[i] = suffix[i + 1]
            .checked_add(weights[i])
            .unwrap_or(u64::MAX);
    }

    // Phase one: the smallest passenger-group size that admits a complete
    // equal split. Monotone in the cap, so a linear sweep from one upward
    // stops at the optimum.
    let min_count = (1..=n)
        .find(|&cap| {
            can_split(
                0,
                0,
                [0u64; MAX_COMPANIONS],
                companions,
                0,
                cap,
                &weights,
                &suffix,
                target,
            )
        })
        .ok_or_else(|| "no equal splitting found (should be impossible)".to_owned())?;

    // Phase two: the smallest product among passenger groups of exactly that
    // size that still leave the rest splittable.
    let mut best = u64::MAX;
    search_product(
        0,
        0,
        [0u64; MAX_COMPANIONS],
        companions,
        0,
        1,
        min_count,
        &weights,
        &suffix,
        target,
        &mut best,
    );
    if best == u64::MAX {
        Err("no valid passenger group found (should be impossible)".to_owned())
    } else {
        Ok(best)
    }
}

/// Cheap viability test for a partially built splitting: the passenger group
/// stays within `target` and its budget, every container group stays within
/// `target`, and every group left short can still be topped up with what
/// remains. The mass invariant `s1 + sum(bins) + rest == groups * target`
/// makes further cross checks follow from these.
fn feasible(
    i: usize,
    s1: u64,
    bins: &[u64; MAX_COMPANIONS],
    companions: usize,
    used1: usize,
    cap: usize,
    w: &[u64],
    suffix: &[u64],
    target: u64,
) -> bool {
    if s1 > target || used1 > cap {
        return false;
    }
    let rest = suffix[i];
    for b in bins[..companions].iter() {
        if *b > target || b.saturating_add(rest) < target {
            return false;
        }
    }
    // Even taking the heaviest `cap - used1` remaining packages cannot bring
    // the passenger group up to `target` -> dead branch.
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

/// Whether the packages from index `i` onward can finish an equal split into
/// `companions + 1` groups of exactly `target` each, with at most `cap`
/// packages ever in the passenger group. The container groups are physically
/// interchangeable, so the bookkeeping keeps their sums in nondecreasing
/// order and places each package into one *distinct* current sum value at
/// most (zero included for a still-empty slot), quotienting out mirrored
/// labelings without losing any distinct physical arrangement.
fn can_split(
    i: usize,
    s1: u64,
    bins: [u64; MAX_COMPANIONS],
    companions: usize,
    used1: usize,
    cap: usize,
    w: &[u64],
    suffix: &[u64],
    target: u64,
) -> bool {
    if !feasible(i, s1, &bins, companions, used1, cap, w, suffix, target) {
        return false;
    }
    if i == w.len() {
        // By the invariant the containers land on target whenever s1 does.
        return s1 == target;
    }
    let v = w[i];
    // One move per distinct container value (they stay sorted ascending, so
    // equal values are adjacent); a still-empty slot is the value 0 and is
    // meaningful only once because all empties tie.
    for pos in 0..companions {
        let take = if bins[pos] == 0 {
            pos == 0 || bins[pos - 1] != 0
        } else {
            pos == 0 || bins[pos] != bins[pos - 1]
        };
        if !take || bins[pos].saturating_add(v) > target {
            continue;
        }
        let mut next = bins;
        next[pos] += v;
        next[..companions].sort_unstable();
        if can_split(i + 1, s1, next, companions, used1, cap, w, suffix, target) {
            return true;
        }
    }
    if used1 < cap && s1.saturating_add(v) <= target {
        can_split(i + 1, s1 + v, bins, companions, used1 + 1, cap, w, suffix, target)
    } else {
        false
    }
}

/// Exhaustive search over passenger groups of exactly `cap` packages that
/// leave the remainder splittable; updates `best` in place with the minimum
/// product found. The heavy-first walk multiplies `p1` by large factors first,
/// so the frozen-product cutoff fires early.
fn search_product(
    i: usize,
    s1: u64,
    bins: [u64; MAX_COMPANIONS],
    companions: usize,
    used1: usize,
    p1: u64,
    cap: usize,
    w: &[u64],
    suffix: &[u64],
    target: u64,
    best: &mut u64,
) {
    if !feasible(i, s1, &bins, companions, used1, cap, w, suffix, target) {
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
    for pos in 0..companions {
        let take = if bins[pos] == 0 {
            pos == 0 || bins[pos - 1] != 0
        } else {
            pos == 0 || bins[pos] != bins[pos - 1]
        };
        if !take || bins[pos].saturating_add(v) > target {
            continue;
        }
        let mut next = bins;
        next[pos] += v;
        next[..companions].sort_unstable();
        search_product(i + 1, s1, next, companions, used1, p1, cap, w, suffix, target, best);
    }
    if used1 < cap && s1.saturating_add(v) <= target {
        search_product(
            i + 1,
            s1 + v,
            bins,
            companions,
            used1 + 1,
            p1.saturating_mul(v),
            cap,
            w,
            suffix,
            target,
            best,
        );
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
    let weights = match parse_weights(&input) {
        Ok(weights) => weights,
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    let (three_way, four_way) = (solve_groups(&weights, 3), solve_groups(&weights, 4));
    let (three_way, four_way) = match (three_way, four_way) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(err), _) | (_, Err(err)) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    println!(
        "Part A (quantum entanglement of the ideal passenger group, three-way balance) : {three_way}"
    );
    println!(
        "Part B (quantum entanglement of the ideal passenger group, four-way balance) : {four_way}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Part One worked example printed in the live statement: ten packages
    /// with weights 1 through 5 and 7 through 11, split three ways (twenty
    /// apiece). Smaller-entanglement groups such as `10 9 1` (90) carry three
    /// packages and lose on count; the winning passenger group is the pair
    /// `11 9`, hence 99.
    #[test]
    fn part_one_statement_example() {
        let weights = parse_weights("1\n2\n3\n4\n5\n7\n8\n9\n10\n11").unwrap();
        assert_eq!(solve_groups(&weights, 3).unwrap(), 99);
    }

    /// Part Two worked example from the same live statement: the same ten
    /// packages split four ways (fifteen apiece). Three arrangements put the
    /// minimum (two) packages in the first group — `11 4`, `10 5`, `8 7` —
    /// and `11 4` has the lowest entanglement, hence 44.
    #[test]
    fn part_two_statement_example() {
        let weights = parse_weights("1\n2\n3\n4\n5\n7\n8\n9\n10\n11").unwrap();
        assert_eq!(solve_groups(&weights, 4).unwrap(), 44);
    }

    /// Degenerate sanity case: nine unit packages split three ways, one
    /// package per group, product 1.
    #[test]
    fn nine_unit_packages_three_groups() {
        let weights = parse_weights("1\n1\n1\n1\n1\n1\n1\n1\n1").unwrap();
        assert_eq!(solve_groups(&weights, 3).unwrap(), 1);
    }

    /// Same units split four ways: each group takes two, passenger product 1.
    #[test]
    fn eight_unit_packages_four_groups() {
        let weights = parse_weights("1\n1\n1\n1\n1\n1\n1\n1").unwrap();
        assert_eq!(solve_groups(&weights, 4).unwrap(), 1);
    }

    /// Total not divisible by the group count is rejected.
    #[test]
    fn indivisible_total_rejected() {
        let weights = parse_weights("1\n2\n3\n4\n5").unwrap();
        assert!(solve_groups(&weights, 4).is_err());
    }
}