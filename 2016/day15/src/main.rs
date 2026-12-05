//! AoC 2016 Day 15: Timing is Everything.
//!
//! Discs tick one position forward each second, wrapping at their size.
//! Pressing the button at time `t` sends a capsule through disc `i` (1-based)
//! at time `t+i`, when the disc sits at position `(start_i + t + i) mod n_i`;
//! every disc must be back at its slot (position 0). Parts search for the
//! earliest `t >= 0` satisfying all discs; Part Two adds the unlisted waiter
//! disc beneath them.

use std::env;
use std::fs;

/// Parse the statement layout `Disc #N has M positions; at time=0, it is at
/// position P.` into `(size, start position)` pairs in listed order.
fn parse_discs(raw: &str) -> Vec<(u64, u64)> {
    raw.lines()
        .filter(|line| line.contains("positions"))
        .map(|line| {
            let nums: Vec<u64> = line
                .split(|c: char| !c.is_ascii_digit())
                .filter_map(|w| w.parse().ok())
                .collect();
            // numbers on the line: disc #N, M positions, time=0, position P
            debug_assert_eq!(nums.get(2), Some(&0), "statement always reports time=0");
            (nums[1], nums[3])
        })
        .collect()
}

/// Earliest `t >= 0` at which the capsule passes every disc: disc `i` (1-based
/// in `discs`) is reached at `t+i` and must read position 0 there.
fn first_pass_time(discs: &[(u64, u64)]) -> u64 {
    // Sizes are small; the period of the whole arrangement is their LCM, and
    // a scan within one period is cheap.
    let gcd = |mut a: u128, mut b: u128| {
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a
    };
    let period = discs
        .iter()
        .fold(1u128, |a, &(n, _)| a / gcd(a, n as u128) * n as u128);
    let mut t = 0u128;
    loop {
        let ok = discs.iter().enumerate().all(|(idx, &(n, start))| {
            (start + t as u64 + (idx as u64 + 1)) % n == 0
        });
        if ok {
            return t as u64;
        }
        t += 1;
        if t > period {
            panic!("no pass within one period; inputs likely inconsistent");
        }
    }
}

fn load_input() -> String {
    let candidates = [
        env::current_dir().ok(),
        option_env!("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from),
    ]
    .into_iter()
    .flatten();
    for base in candidates {
        let path = base.join("input.txt");
        if let Ok(txt) = fs::read_to_string(&path) {
            return txt;
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn main() {
    let raw = load_input();
    let discs = parse_discs(&raw);

    // Part One (live statement): "What is the first time you can press the
    // button to get a capsule?" — through the listed discs only.
    println!(
        "Part A (first pass through the {} listed discs) : {}",
        discs.len(),
        first_pass_time(&discs)
    );

    // Part Two (live statement): after the first capsule the machine adds one
    // more disc below the bottom one — 11 positions, starting at position 0 —
    // then re-reports the original configuration as if it were time=0.
    let mut rearranged = discs.clone();
    rearranged.push((11, 0));
    println!(
        "Part B (first pass with the extra 11-position disc) : {}",
        first_pass_time(&rearranged)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live statement: the two-disc example (5 positions at 4, 2 positions at
    /// 1) passes exactly when the button is pressed at time 5 — and no earlier
    /// time works.
    #[test]
    fn statement_two_disc_example_first_pass_at_5() {
        let discs = parse_discs(
            "Disc #1 has 5 positions; at time=0, it is at position 4.\n\
             Disc #2 has 2 positions; at time=0, it is at position 1.",
        );
        assert_eq!(discs, vec![(5, 4), (2, 1)]);
        assert_eq!(first_pass_time(&discs), 5);
        // The statement walks time=0: disc 1 aligns (4->0) but disc 2 bounces
        // (1->1). Pin both readings.
        assert_eq!((4 + 0 + 1) % 5, 0);
        assert_ne!((1 + 0 + 2) % 2, 0);
    }

    /// Live statement: waiting until time=5, disc 1 has ticked 5+1=6 times to
    /// position 0 and disc 2 has ticked 5+2=7 times, also to position 0.
    #[test]
    fn statement_time_5_walk_matches_modulo_readings() {
        let discs = vec![(5u64, 4), (2u64, 1)];
        for (idx, &(n, start)) in discs.iter().enumerate() {
            assert_eq!((start + 5 + idx as u64 + 1) % n, 0);
        }
    }

    /// Sanity guard: a single disc of size n starting at s first lets the
    /// capsule through when (s + t + 1) wraps to 0.
    #[test]
    fn single_disc_pass_time_is_wraparound_point() {
        assert_eq!(first_pass_time(&[(4, 3)]), 0);
        assert_eq!(first_pass_time(&[(4, 2)]), 1);
        assert_eq!(first_pass_time(&[(4, 1)]), 2);
        assert_eq!(first_pass_time(&[(4, 0)]), 3);
        assert_eq!(first_pass_time(&[(3, 0)]), 2);
    }
}