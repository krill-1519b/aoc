//! Day 1: Inverse Captcha
//!
//! Re-derived from the live statement (Part One): review a circular sequence
//! of digits and find the sum of all digits that match the next digit in the
//! list ("the digit after the last digit is the first digit in the list").
//! Worked examples printed in the statement: `1122` produces 3 (`1 + 2`) —
//! the first and third digits match their successors; `1111` produces 4 —
//! every digit matches the next; `1234` produces 0 — nothing matches;
//! `91212129` produces 9 — only the last digit matches its successor.
//!
//! Part Two (live statement): "instead of considering the next digit, it
//! wants you to consider the digit halfway around the circular list … if your
//! list contains 10 items, only include a digit in your sum if the digit
//! 10/2 = 5 steps forward matches it"; the input has an even number of
//! elements. Worked examples printed in the statement: `1212` produces 6 —
//! 4 items, all four digits match the digit 2 items ahead; `1221` produces 0
//! — every comparison is between a 1 and a 2; `123425` produces 4 — both 2s
//! match each other, no other digit does; `123123` produces 12; `12131415`
//! produces 4.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Sum of the digits that equal their immediate clockwise neighbour, the
/// sequence being circular.
fn adjacent_matches(digits: &[u8]) -> u64 {
    debug_assert!(digits.iter().all(|&d| d.is_ascii_digit()));
    let n = digits.len();
    if n == 0 {
        return 0;
    }
    digits
        .iter()
        .enumerate()
        .filter(|&(i, &d)| d == digits[(i + 1) % n])
        .map(|(_, &d)| (d - b'0') as u64)
        .sum()
}

fn adjacent_matches_text(input: &str) -> u64 {
    let digits: Vec<u8> = input.bytes().filter(|&b| b.is_ascii_digit()).collect();
    adjacent_matches(&digits)
}

/// Sum of the digits that equal the digit `n/2` steps ahead on an even-length
/// circular list (Part Two).
fn halfway_matches(digits: &[u8]) -> Option<u64> {
    debug_assert!(digits.iter().all(|&d| d.is_ascii_digit()));
    let n = digits.len();
    if n == 0 || n % 2 != 0 {
        return None;
    }
    let step = n / 2;
    Some(
        digits
            .iter()
            .enumerate()
            .filter(|&(i, &d)| d == digits[(i + step) % n])
            .map(|(_, &d)| (d - b'0') as u64)
            .sum(),
    )
}

fn halfway_matches_text(input: &str) -> u64 {
    let digits: Vec<u8> = input.bytes().filter(|&b| b.is_ascii_digit()).collect();
    halfway_matches(&digits).unwrap_or_else(|| {
        eprintln!("input length {} is empty or odd", digits.len());
        process::exit(1);
    })
}

fn load_input() -> String {
    let mut candidates = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join("input.txt"));
    }
    if let Ok(manifest) = env::var("CARGO_MANIFEST_DIR") {
        candidates.push(PathBuf::from(manifest).join("input.txt"));
    }
    for path in candidates {
        if path.is_file() {
            return fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("could not read {}: {}", path.display(), e);
                process::exit(1);
            });
        }
    }
    eprintln!("input.txt not found");
    process::exit(1);
}

fn main() {
    let input = load_input();
    println!(
        "Part A (matching adjacent circular digits) : {}",
        adjacent_matches_text(&input)
    );
    println!(
        "Part B (matching the digit halfway around) : {}",
        halfway_matches_text(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // Vectors exactly as printed in the live puzzle statement.
    #[test]
    fn statement_examples() {
        assert_eq!(adjacent_matches_text("1122"), 3);
        assert_eq!(adjacent_matches_text("1111"), 4);
        assert_eq!(adjacent_matches_text("1234"), 0);
        assert_eq!(adjacent_matches_text("91212129"), 9);
    }

    #[test]
    fn empty_and_single() {
        assert_eq!(adjacent_matches_text(""), 0);
        // A single digit wraps onto itself and therefore matches.
        assert_eq!(adjacent_matches_text("7"), 7);
    }

    // Vectors exactly as printed in the live Part Two statement: `1212` → 6,
    // `1221` → 0, `123425` → 4, `123123` → 12, `12131415` → 4.
    #[test]
    fn halfway_statement_examples() {
        assert_eq!(halfway_matches(&b"1212"[..]), Some(6));
        assert_eq!(halfway_matches(&b"1221"[..]), Some(0));
        assert_eq!(halfway_matches(&b"123425"[..]), Some(4));
        assert_eq!(halfway_matches(&b"123123"[..]), Some(12));
        assert_eq!(halfway_matches(&b"12131415"[..]), Some(4));
    }

    #[test]
    fn halfway_rejects_odd() {
        assert_eq!(halfway_matches(&b"123"[..]), None);
        assert_eq!(halfway_matches(&b""[..]), None);
    }
}