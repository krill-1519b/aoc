//! AoC 2016 Day 20: Firewall Rules.
//!
//! The firewall blacklist is a list of inclusive ranges of 32-bit IP values
//! (0 through 4294967295) that are NOT allowed; everything outside the union
//! of the ranges passes. Overlapping ranges merge into disjoint ones. Part
//! One wants the lowest value outside that union; Part Two counts all values
//! in the 32-bit universe left free.

use std::env;
use std::fs;
use std::path::PathBuf;

/// Parse `start-end` lines into inclusive `(start, end)` pairs.
fn parse_ranges(input: &str) -> Vec<(u64, u64)> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut p = l.trim().split('-');
            let a = p.next().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or_else(|| panic!("bad start in line {l:?}"));
            let b = p.next().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or_else(|| panic!("missing end in line {l:?}"));
            assert!(a <= b, "inverted range {a}-{b}");
            (a, b)
        })
        .collect()
}

/// Merge inclusive ranges into disjoint, strictly increasing ones.
fn merge(ranges: &[(u64, u64)]) -> Vec<(u64, u64)> {
    let mut sorted = ranges.to_vec();
    sorted.sort_unstable_by_key(|&(a, _)| a);
    let mut out: Vec<(u64, u64)> = Vec::new();
    for (a, b) in sorted {
        match out.last_mut() {
            Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b), // overlap or touch: merge
            _ => out.push((a, b)),
        }
    }
    out
}

/// Lowest IP value not covered by any range. Ranges are assumed within the
/// valid 32-bit universe, so an answer always exists at or before 4294967295.
fn lowest_allowed(ranges: &[(u64, u64)]) -> u64 {
    let m = merge(ranges);
    let mut ip = 0u64;
    for &(a, b) in &m {
        if ip < a {
            return ip;
        }
        ip = b + 1;
    }
    ip
}

/// Number of IP values in [lo, hi] not covered by any range.
fn count_allowed(ranges: &[(u64, u64)], lo: u64, hi: u64) -> u64 {
    let m = merge(ranges);
    let mut free = 0u64;
    let mut cur = lo;
    for &(a, b) in &m {
        if a > hi {
            break;
        }
        let a = a.max(lo);
        let b = b.min(hi);
        if a > cur {
            free += a - cur;
        }
        cur = cur.max(b + 1);
    }
    if cur <= hi {
        free += hi - cur + 1;
    }
    free
}

const U32_MAX: u64 = 4_294_967_295;

/// Part One: lowest-valued IP that is not blocked.
fn final_ip(input: &str) -> u64 {
    lowest_allowed(&parse_ranges(input))
}

/// Part Two: how many IP addresses are not blocked (whole 0..=4294967295).
fn open_count(input: &str) -> u64 {
    count_allowed(&parse_ranges(input), 0, U32_MAX)
}

fn main() {
    let input = load_input();
    println!("Part A (lowest allowed IP) : {}", final_ip(&input));
    println!("Part B (IPs not blocked) : {}", open_count(&input));
}

fn load_input() -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = std::env::current_dir() {
        candidates.push(dir.join("input.txt"));
    }
    if let Ok(dir) = env::var("CARGO_MANIFEST_DIR") {
        candidates.push(PathBuf::from(dir).join("input.txt"));
    }
    for path in candidates {
        if path.exists() {
            return fs::read_to_string(&path).expect("failed to read input.txt");
        }
    }
    eprintln!("could not find input.txt");
    std::process::exit(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\n5-8\n0-2\n4-7";

    #[test]
    fn statement_example_lowest() {
        // With only 0..=9 valid and blacklist 5-8 / 0-2 / 4-7, the only
        // allowed IPs are 3 and 9, so the lowest allowed is 3.
        assert_eq!(final_ip(EXAMPLE), 3);
    }

    #[test]
    fn statement_example_free_count() {
        // Same blacklist over the 0..=9 universe leaves exactly two allowed
        // IPs (3 and 9).
        assert_eq!(count_allowed(&[(5, 8), (0, 2), (4, 7)], 0, 9), 2);
    }
}