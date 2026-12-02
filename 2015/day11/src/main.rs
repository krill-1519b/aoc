//! AoC 2015 Day 11 — "Corporate Policy"
//!
//! Santa rolls his old password forward like an odometer (`xx -> xy -> xz ->
//! ya -> yb`, rightmost letter increases, `z` wraps to `a`) and stops at the
//! first candidate that satisfies corporate policy:
//!
//! - contains an increasing straight of at least three letters (`abc` ...
//!   `xyz`, no skipping),
//! - contains none of the confusing letters `i`, `o`, `l`,
//! - contains at least two different, non-overlapping pairs (`aa`, `bb`, ...).
//!
//! Part A: the next valid password after the input.
//! Part B: the next valid password after that one.
//!
//! Straight brute force over the ~16.7M possible 8-letter passwords is fast
//! enough (tens of millions of cheap checks at most), so no smarter search is
//! needed.

/// One odometer step on a lowercase password string.
fn increment(pw: &[u8]) -> Vec<u8> {
    let mut out = pw.to_vec();
    let mut i = out.len() - 1;
    loop {
        if out[i] == b'z' {
            out[i] = b'a';
            if i == 0 {
                // every position wrapped: all 'a's now (can't happen for the
                // puzzle inputs, but keeps the function total)
                return out;
            }
            i -= 1;
        } else {
            out[i] += 1;
            return out;
        }
    }
}

/// Requirement: at least one run of three ascending consecutive letters.
/// (Any straight containing `i`/`o`/`l` would already be rejected by the
/// forbidden-letter check, so they need no special treatment here.)
fn has_straight(pw: &[u8]) -> bool {
    pw.windows(3).any(|w| w[0] + 1 == w[1] && w[1] + 1 == w[2])
}

/// Requirement: two or more non-overlapping equal-letter pairs. Scanning left
/// to right and skipping both members of each pair found makes matches never
/// overlap.
fn pair_count(pw: &[u8]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i + 1 < pw.len() {
        if pw[i] == pw[i + 1] {
            count += 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    count
}

/// Full corporate-policy check for an 8-letter candidate.
pub fn is_valid(pw: &[u8]) -> bool {
    !pw.iter().any(|c| matches!(c, b'i' | b'o' | b'l'))
        && has_straight(pw)
        && pair_count(pw) >= 2
}

/// First policy-valid password strictly after `start`.
pub fn next_password(start: &str) -> String {
    let mut cur = start.trim().as_bytes().to_vec();
    assert!(
        cur.len() == 8 && cur.iter().all(|b| matches!(b, b'a'..=b'z')),
        "input must be exactly eight lowercase letters"
    );
    loop {
        cur = increment(&cur);
        if is_valid(&cur) {
            return String::from_utf8(cur).unwrap();
        }
    }
}

/// Part A: next valid password after the input.
pub fn part_a(input: &str) -> String {
    next_password(input)
}

/// Part B: next valid password after the Part A answer.
pub fn part_b(input: &str) -> String {
    next_password(&next_password(input))
}

fn read_input() -> String {
    std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir")
}

fn main() {
    let input = read_input();
    println!("Part A (next valid password): {}", part_a(&input));
    println!("Part B (next after that): {}", part_b(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Re-derived from the live statement: "The next password after `abcdefgh`
    /// is `abcdffaa`." (`abcd` supplies the straight; `ff` and `aa` the pairs.)
    #[test]
    fn statement_next_of_abcdefgh() {
        assert_eq!(next_password("abcdefgh"), "abcdffaa");
    }

    /// Re-derived from the live statement: "The next password after `ghijklmn`
    /// is `ghjaabcc`, because you eventually skip all the passwords that start
    /// with `ghi...`, since `i` is not allowed."
    #[test]
    fn statement_next_of_ghijklmn() {
        assert_eq!(next_password("ghijklmn"), "ghjaabcc");
    }

    /// Statement example of a requirement-2 failure: contains `i` and `l`.
    #[test]
    fn hijklmmn_rejected_for_confusing_letters() {
        assert!(!is_valid(b"hijklmmn"));
    }

    /// Statement example of a requirement-1 failure: `abbceffg` has pairs
    /// (`bb`, `ff`) but no three-letter straight.
    #[test]
    fn abbceffg_rejected_for_missing_straight() {
        assert!(!is_valid(b"abbceffg"));
    }

    /// Statement example of a requirement-3 failure: "it only has one double
    /// letter (`bb`)."
    #[test]
    fn abbcegjk_rejected_for_single_pair() {
        assert!(!is_valid(b"abbcegjk"));
        // and it also lacks a three-letter straight, but the statement calls
        // out the single pair as its disqualifier
        assert_eq!(pair_count(b"abbcegjk"), 1);
        assert!(!has_straight(b"abbcegjk"));
    }

    /// Odometer semantics re-derived from the live statement's counting chain
    /// "`xx`, `xy`, `xz`, `ya`, `yb`, and so on".
    #[test]
    fn increment_wraps_like_counting() {
        assert_eq!(increment(b"xx"), b"xy".to_vec());
        assert_eq!(increment(b"xz"), b"ya".to_vec());
        assert_eq!(increment(b"az"), b"ba".to_vec());
    }
}