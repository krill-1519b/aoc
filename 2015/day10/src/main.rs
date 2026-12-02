//! AoC 2015 Day 10 — "Elves Look, Elves Say"
//!
//! Look-and-say: replace each maximal run of identical digits with the run
//! length followed by the digit, e.g. `211` = "one two, two ones" -> `1221`.
//!
//! Part A: length of the sequence after applying this 40 times to the input.
//! Part B: same, applied 50 times.
//!
//! Each round is O(n) over the current string; ~50 rounds total, dominated by
//! the final hundreds-of-millions-of-bytes string. Two scratch buffers that
//! get swapped keep churn minimal. Runs longer than 9 digits (impossible from
//! single-digit seeds, but possible for arbitrary inputs) are written in full
//! decimal form rather than assumed single-digit.

/// One look-and-say step: every run `[d × n]` becomes the decimal digits of
/// `n` followed by `d`. Appended into `dst` after clearing it.
fn step_into(src: &[u8], dst: &mut Vec<u8>) {
    dst.clear();
    let mut i = 0;
    while i < src.len() {
        let d = src[i];
        let mut j = i + 1;
        while j < src.len() && src[j] == d {
            j += 1;
        }
        let run = j - i;
        let mut digits = [0u8; 20];
        let mut k = 0usize;
        let mut m = run;
        while m > 0 {
            digits[k] = b'0' + (m % 10) as u8;
            k += 1;
            m /= 10;
        }
        for idx in (0..k).rev() {
            dst.push(digits[idx]);
        }
        dst.push(d);
        i = j;
    }
}

/// All digits of `start` after `rounds` iterations (0 = unchanged).
fn apply_rounds(start: &str, rounds: usize) -> Vec<u8> {
    let mut cur: Vec<u8> = start.trim().as_bytes().to_vec();
    assert!(
        !cur.is_empty() && cur.iter().all(|b| b.is_ascii_digit()),
        "input must be non-empty all-digit text"
    );
    let mut next = Vec::new();
    for _ in 0..rounds {
        step_into(&cur, &mut next);
        std::mem::swap(&mut cur, &mut next);
    }
    cur
}

/// Part A: length after 40 applications.
pub fn length_after_40(input: &str) -> usize {
    apply_rounds(input, 40).len()
}

/// Part B: length after 50 applications.
pub fn length_after_50(input: &str) -> usize {
    apply_rounds(input, 50).len()
}

fn read_input() -> String {
    std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir")
}

fn main() {
    let input = read_input();
    println!("Part A (length after 40 iterations): {}", length_after_40(&input));
    println!("Part B (length after 50 iterations): {}", length_after_50(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Re-derived by hand from the live statement: "`211` is read as 'one
    /// two, two ones', which becomes `1221` (`1` `2`, `2` `1`s)."
    #[test]
    fn statement_example_211_becomes_1221() {
        assert_eq!(apply_rounds("211", 1), b"1221".to_vec());
    }

    /// Continuing the same example chain by hand:
    ///   step 2: `1221` = one 1, two 2s, one 1      -> `112211`
    ///   step 3: `112211` = two 1s, two 2s, two 1s  -> `212221`
    #[test]
    fn statement_example_chain_two_and_three() {
        assert_eq!(apply_rounds("211", 2), b"112211".to_vec());
        assert_eq!(apply_rounds("211", 3), b"212221".to_vec());
    }

    /// Zero rounds is the identity.
    #[test]
    fn zero_rounds_is_identity() {
        assert_eq!(apply_rounds("7", 0), b"7".to_vec());
    }

    /// Runs longer than nine digits must be written in full decimal form
    /// (e.g. eleven 1s -> `111`), keeping the reading consistent even though
    /// the official puzzle inputs never reach this case.
    #[test]
    fn long_runs_use_full_decimal_count() {
        assert_eq!(apply_rounds("11111111111", 1), b"111".to_vec());
    }
}