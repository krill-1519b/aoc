//! Day 20: Infinite Elves and the Infinite House.
//!
//! Santa's street has houses numbered 1, 2, 3, .... Elf number k delivers to
//! houses k, 2k, 3k, ... and drops `10 * k` presents at each one, so house h
//! collects `10 * sigma(h)` (Part One). Part Two changes both rules: every
//! elf stops after its first `ELF_VISITS` houses and delivers `PART_TWO_FACTOR
//! * k` at each one (wording verified from the live statement: stop after
//! 50 houses, eleven times the elf's number).
//!
//! Totals for a whole window [1, limit] come from one sieve-style pass:
//! Part One adds `10 * k` to each multiple of k (O(limit log limit) adds);
//! Part Two writes the contribution `11 * k` at house k*q for q = 1..=visits
//! (O(visits * H_visits * limit)). Values saturate at u32::MAX; the puzzle
//! targets sit far below that, and saturation can only raise values that are
//! already enormous, so the "reached target" comparison stays exact. The
//! window doubles until an answer appears — 4_000_000 already provably
//! contains one for the live target, since every house h receives at least
//! 10*(h + 1) in Part One and at least 11*h in Part Two (its own elf).

use std::env;
use std::fs;

/// Part Two: each elf delivers to at most this many of its own houses.
const ELF_VISITS: u32 = 50;

/// Part Two: presents per house are eleven times the elf's number.
const PART_TWO_FACTOR: u32 = 11;

/// Presents received by houses 1..=limit when every elf visits all of its
/// multiples. Index 0 is unused and stays zero.
fn presents_unlimited(limit: usize) -> Vec<u32> {
    let mut total = vec![0u32; limit + 1];
    for elf in 1..=limit {
        let gifts = 10u32.saturating_mul(elf as u32);
        for house in (elf..=limit).step_by(elf) {
            total[house] = total[house].saturating_add(gifts);
        }
    }
    total
}

/// Presents received by houses 1..=limit when each elf visits only its first
/// `visits` houses and gives `factor * k` per visit. House h gets elf k iff
/// k | h and h/k <= visits.
fn presents_capped(limit: usize, visits: u32, factor: u32) -> Vec<u32> {
    let mut total = vec![0u32; limit + 1];
    let visits = visits as usize;
    for q in 1..=visits {
        for k in 1..=limit / q {
            let gifts = factor.saturating_mul(k as u32);
            total[q * k] = total[q * k].saturating_add(gifts);
        }
    }
    total
}

/// Lowest house number (from index 1 on) whose present total reaches `target`.
fn lowest_house(total: &[u32], target: u64) -> Option<usize> {
    let target = u32::try_from(target).ok()?;
    total.iter().position(|&presents| presents >= target)
}

fn find_lowest_house(
    mut fill: impl FnMut(usize) -> Vec<u32>,
    target: u64,
) -> Result<usize, String> {
    let mut window = 4_000_000usize;
    loop {
        let total = fill(window);
        if let Some(house) = lowest_house(&total, target) {
            return Ok(house);
        }
        window = window
            .checked_mul(2)
            .ok_or_else(|| "window overflowed before reaching the target".to_string())?;
    }
}

/// Parse the raw input (a single integer: the present-count target).
fn parse_target(input: &str) -> Result<u64, String> {
    let text = input.trim();
    text.parse::<u64>()
        .map_err(|_| format!("input is not a plain integer: {text:?}"))
}

fn part_one(input: &str) -> Result<usize, String> {
    let target = parse_target(input)?;
    find_lowest_house(presents_unlimited, target)
}

fn part_two(input: &str) -> Result<usize, String> {
    let target = parse_target(input)?;
    find_lowest_house(
        move |limit| presents_capped(limit, ELF_VISITS, PART_TWO_FACTOR),
        target,
    )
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
    let input = load_input();
    let part_a = part_one(&input).expect("part one");
    let part_b = part_two(&input).expect("part two");
    println!("Part A (lowest house receiving at least the target presents) : {part_a}");
    println!("Part B (same, but each elf visits only its first {ELF_VISITS} houses) : {part_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement table, re-derived from the live puzzle page: elves deliver
    /// 10 times their number, so houses 1..9 collect
    /// 10, 30, 40, 70, 60, 120, 80, 150, 130 (e.g. house 4: elves 1, 2, 4
    /// give 10 + 20 + 40 = 70).
    #[test]
    fn first_nine_houses_match_statement_table() {
        assert_eq!(
            presents_unlimited(9),
            vec![0, 10, 30, 40, 70, 60, 120, 80, 150, 130]
        );
    }

    /// Same table read through the lowest-house question asked by the
    /// statement ("at least as many presents"): the first house reaching 120
    /// is house 6, the first reaching 121 (and 130) is house 8 with 150.
    #[test]
    fn lowest_house_over_statement_table() {
        let total = presents_unlimited(9);
        assert_eq!(lowest_house(&total, 10), Some(1));
        assert_eq!(lowest_house(&total, 30), Some(2));
        assert_eq!(lowest_house(&total, 120), Some(6));
        assert_eq!(lowest_house(&total, 121), Some(8));
        assert_eq!(lowest_house(&total, 130), Some(8));
        assert_eq!(lowest_house(&total, 150), Some(8));
    }

    /// With one visit per elf, house h is visited only by elf h itself:
    /// exactly 11*h presents under the Part Two factor.
    #[test]
    fn single_visit_is_eleven_times_the_house_number() {
        assert_eq!(
            presents_capped(10, 1, PART_TWO_FACTOR),
            vec![0, 11, 22, 33, 44, 55, 66, 77, 88, 99, 110]
        );
    }

    /// Two visits per elf (factor 11), house 6: elf 3 (its second house, 33)
    /// and elf 6 (its first house, 66) qualify; elves 1 and 2 would need
    /// their sixth and third houses. Total 99.
    #[test]
    fn two_visits_cap_on_six() {
        let total = presents_capped(6, 2, PART_TWO_FACTOR);
        assert_eq!(total[6], 99);
    }

    /// Below the cap and with the Part One factor, the capped scheme must
    /// reproduce the unlimited table: for houses <= 50 every divisor's
    /// quotient h/k is at most 50, so no visit is ever cut off. Checking
    /// against the statement-verified Part One values exercises the same
    /// accumulation loop that Part Two uses.
    #[test]
    fn cap_matches_unlimited_within_fifty() {
        assert_eq!(presents_capped(50, ELF_VISITS, 10), presents_unlimited(50));
    }
}