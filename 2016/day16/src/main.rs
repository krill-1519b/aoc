//! AoC 2016 Day 16: Dragon Checksum.
//!
//! Build a modified dragon curve from the seed: repeatedly replace `a` with
//! `a + "0" + reverse(complement(a))` until at least `target` bits exist, then
//! keep exactly the first `target`. The checksum halves that string by pairing
//! each non-overlapping pair (matching -> '1', differing -> '0') and repeats
//! while the result length is even; the odd-length string is the answer.

use std::env;
use std::fs;

/// One dragon-curve round on bit values (0/1): `a + [0] + reverse(complement(a))`.
fn one_pass(bits: &[u8]) -> Vec<u8> {
    let mut next = Vec::with_capacity(bits.len() * 2 + 1);
    next.extend_from_slice(bits);
    next.push(0);
    for &bit in bits.iter().rev() {
        next.push(bit ^ 1);
    }
    next
}

/// Fill the disk to exactly `target` bits starting from the seed text.
fn dragon_fill(seed: &str, target: usize) -> Vec<u8> {
    let mut cur: Vec<u8> = seed.bytes().map(|b| b - b'0').collect();
    while cur.len() < target {
        cur = one_pass(&cur);
    }
    cur.truncate(target);
    cur
}

/// Pair-halve checksum, repeated until the string has odd length.
fn checksum_string(bits: &[u8]) -> String {
    let mut cur = bits.to_vec();
    while cur.len() % 2 == 0 {
        let mut next = Vec::with_capacity(cur.len() / 2);
        for i in (0..cur.len()).step_by(2) {
            next.push(if cur[i] == cur[i + 1] { 1 } else { 0 });
        }
        cur = next;
    }
    cur.iter().map(|&b| (b + b'0') as char).collect()
}

/// End-to-end: fill the disk then compute its checksum.
fn disk_checksum(seed: &str, target: usize) -> String {
    checksum_string(&dragon_fill(seed, target))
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
            return txt.trim_end().to_string();
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn main() {
    let seed = load_input();

    // Part One (live statement): "The first disk you have to fill has length
    // 272."
    const PART_ONE_DISK: usize = 272;
    println!(
        "Part A (checksum of a {}-bit dragon-curve fill) : {}",
        PART_ONE_DISK,
        disk_checksum(&seed, PART_ONE_DISK)
    );

    // Part Two (live statement): "The second disk you have to fill has length
    // 35651584." Same seed, a ~35-megabit fill.
    const PART_TWO_DISK: usize = 35_651_584;
    println!(
        "Part B (checksum of a {}-bit dragon-curve fill) : {}",
        PART_TWO_DISK,
        disk_checksum(&seed, PART_TWO_DISK)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(s: &str) -> Vec<u8> {
        s.bytes().map(|c| c - b'0').collect()
    }

    /// Live statement, four single-round dragon examples after one step.
    #[test]
    fn statement_single_round_examples() {
        assert_eq!(one_pass(&bits("1")), bits("100"));
        assert_eq!(one_pass(&bits("0")), bits("001"));
        assert_eq!(one_pass(&bits("11111")), bits("11111000000"));
        assert_eq!(
            one_pass(&bits("111100001010")),
            bits("1111000010100101011110000")
        );
    }

    /// Live statement, standalone checksum worked example: the first 12 chars
    /// 110010110100 reduce over two halving rounds to the odd-length 100.
    #[test]
    fn statement_checksum_example_12() {
        assert_eq!(checksum_string(&bits("110010110100")), "100");
    }

    /// Live statement, full pipeline example: initial state 10000 filling a
    /// 20-bit disk yields first 20 chars 10000011110010000111, whose checksum
    /// is 01100. Also pins the intermediate 11-char round-1 value.
    #[test]
    fn statement_full_pipeline_example_20() {
        let after_round1 = dragon_fill("10000", 11);
        assert_eq!(after_round1, bits("10000011110"));
        let filled = dragon_fill("10000", 20);
        assert_eq!(filled, bits("10000011110010000111"));
        assert_eq!(disk_checksum("10000", 20), "01100");
    }

    /// Guard: checksum stops immediately when the input already has odd length.
    #[test]
    fn checksum_odd_length_is_fixed_point() {
        // 3 bits: pairs 10->0? no: only whole non-overlapping pairs count;
        // odd length means no rounding occurs at all.
        assert_eq!(checksum_string(&bits("011")), "011");
        assert_eq!(checksum_string(&bits("1")), "1");
    }
}