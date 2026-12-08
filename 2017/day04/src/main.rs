//! Day 4: High-Entropy Passphrases
//!
//! Re-derived from the live statement (Part One): "A new system policy has
//! been put in place that requires all accounts to use a passphrase instead
//! of simply a password. A passphrase consists of a series of words
//! (lowercase letters) separated by spaces. To ensure security, a valid
//! passphrase must contain no duplicate words." Worked bullets printed in
//! the statement:
//!
//! - `aa bb cc dd ee` is valid.
//! - `aa bb cc dd aa` is not valid - the word aa appears more than once.
//! - `aa bb cc dd aaa` is valid - aa and aaa count as different words.
//!
//! The answer is how many passphrases of the puzzle input are valid.
//!
//! Re-derived from the live statement (Part Two): "a valid passphrase must
//! contain no two words that are anagrams of each other - that is, a
//! passphrase is invalid if any word's letters can be rearranged to form any
//! other word in the passphrase." Worked bullets printed in the statement:
//!
//! - `abcde fghij` is a valid passphrase.
//! - `abcde xyz ecdab` is not valid - the letters from the third word can be
//!   rearranged to form the first word.
//! - `a ab abc abd abf abj` is a valid passphrase, because all letters need
//!   to be used when forming another word.
//! - `iiii oiii ooii oooi oooo` is valid.
//! - `oiii ioii iioi iiio` is not valid - any of these words can be
//!   rearranged to form any other word.
//!
//! The answer is how many passphrases remain valid under this stricter rule.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Loads `input.txt` from the current directory, falling back to the crate
/// manifest dir.
fn load_input() -> String {
    for base in [".", env!("CARGO_MANIFEST_DIR")] {
        let path = PathBuf::from(base).join("input.txt");
        if path.is_file() {
            return fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("failed to read {}: {e}", path.display());
                process::exit(1);
            });
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

/// A passphrase is valid when it contains no duplicate words — i.e. every
/// whitespace-separated word occurs exactly once. Distinct spellings count
/// as distinct words (`aa` vs `aaa`).
fn is_valid(line: &str) -> bool {
    let mut seen = HashSet::new();
    for word in line.split_whitespace() {
        if !seen.insert(word) {
            return false;
        }
    }
    true
}

/// Part One: count the valid passphrases in the raw input text. A line is a
/// passphrase candidate only if it carries at least one word; blank or
/// whitespace-only lines add nothing, so the full answer over empty input
/// is 0.
pub fn valid_passphrases(input: &str) -> usize {
    input
        .lines()
        .filter(|line| line.split_whitespace().next().is_some())
        .filter(|line| is_valid(line))
        .count()
}

/// Canonical anagram key for a word: its letters sorted into a fixed order.
/// Two words are anagrams of each other iff they share this key (and hence
/// have the same length and multiset of letters).
fn anagram_key(word: &str) -> String {
    let mut chars: Vec<char> = word.chars().collect();
    chars.sort_unstable();
    chars.into_iter().collect()
}

/// A passphrase is valid under the stricter policy when no two of its words
/// are anagrams — i.e. every word's canonical anagram key occurs exactly
/// once. Words of different lengths can never be anagrams, so their keys are
/// automatically distinct.
fn is_valid_no_anagrams(line: &str) -> bool {
    let mut seen = HashSet::new();
    for word in line.split_whitespace() {
        if !seen.insert(anagram_key(word)) {
            return false;
        }
    }
    true
}

/// Part Two: count the passphrases that stay valid under the no-anagrams
/// policy. A line is a candidate only if it carries at least one word; blank
/// or whitespace-only lines add nothing, so empty input yields 0.
pub fn valid_passphrases_no_anagrams(input: &str) -> usize {
    input
        .lines()
        .filter(|line| line.split_whitespace().next().is_some())
        .filter(|line| is_valid_no_anagrams(line))
        .count()
}

fn main() {
    let input = load_input();
    println!(
        "Part A (passphrases with no duplicate words) : {}",
        valid_passphrases(&input)
    );
    println!(
        "Part B (passphrases with no anagram pairs)   : {}",
        valid_passphrases_no_anagrams(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All three worked bullets printed in the statement.
    #[test]
    fn statement_examples_part_one() {
        assert_eq!(valid_passphrases("aa bb cc dd ee"), 1);
        assert_eq!(valid_passphrases("aa bb cc dd aa"), 0);
        assert_eq!(valid_passphrases("aa bb cc dd aaa"), 1);
    }

    #[test]
    fn mixed_lines_and_empty_input() {
        assert_eq!(
            valid_passphrases("aa bb\naa aa\nzz yy xx\n\n"),
            2
        );
        assert_eq!(valid_passphrases(""), 0);
        assert_eq!(valid_passphrases("   \n  "), 0);
        assert_eq!(valid_passphrases("solo"), 1);
    }

    /// Anchor check over the real input (512 lines).
    #[test]
    fn real_input_part_one() {
        let input = load_input();
        assert_eq!(input.lines().count(), 512);
        assert_eq!(valid_passphrases(&input), 455);
    }

    /// All five worked bullets printed in the Part Two statement.
    #[test]
    fn statement_examples_part_two() {
        // valid: abcde and fghij share no anagram key
        assert_eq!(valid_passphrases_no_anagrams("abcde fghij"), 1);
        // invalid: ecdab rearranges to abcde
        assert_eq!(valid_passphrases_no_anagrams("abcde xyz ecdab"), 0);
        // valid: all words use every letter; distinct lengths never collide
        assert_eq!(valid_passphrases_no_anagrams("a ab abc abd abf abj"), 1);
        // valid: each has a different count of o's among four letters
        assert_eq!(valid_passphrases_no_anagrams("iiii oiii ooii oooi oooo"), 1);
        // invalid: all four words are the same multiset (two o, two i)
        assert_eq!(valid_passphrases_no_anagrams("oiii ioii iioi iiio"), 0);
    }

    #[test]
    fn part_two_mixed_lines_and_empty_input() {
        assert_eq!(
            valid_passphrases_no_anagrams("aa bb\nabcd bcda\nsolo\n\n"),
            2
        );
        assert_eq!(valid_passphrases_no_anagrams(""), 0);
        assert_eq!(valid_passphrases_no_anagrams("   \n  "), 0);
        // A single word is trivially valid under both policies.
        assert_eq!(valid_passphrases_no_anagrams("zzz"), 1);
        // Words that are duplicates in Part One may still be valid here if
        // ... they are not anagrams — but exact duplicates ARE anagrams, so a
        // repeated word always fails Part Two as well.
        assert_eq!(valid_passphrases_no_anagrams("aa aa"), 0);
    }

    /// A passphrase valid in Part One can drop out in Part Two (anagram pair
    /// that is not a literal duplicate): `abcde` vs `ecdab`.
    #[test]
    fn part_two_is_stricter_than_part_one() {
        let line = "abcde ecdab";
        assert!(is_valid(line));
        assert!(!is_valid_no_anagrams(line));
    }

    /// Anchor checks over the real input (512 lines).
    #[test]
    fn real_input_part_two() {
        let input = load_input();
        assert_eq!(valid_passphrases_no_anagrams(&input), 186);
    }
}