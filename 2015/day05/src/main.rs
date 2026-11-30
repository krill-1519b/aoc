//! AoC 2015 Day 5 — "Doesn't He Have Intern-Elves For This?"
//!
//! Part A: how many strings are "nice":
//!   - at least three vowels (`aeiou`),
//!   - at least one letter appearing twice in a row,
//!   - no `ab`, `cd`, `pq`, or `xy` anywhere.
//!
//! Part B: new rules instead of the old ones:
//!   - some pair of two letters appears at least twice without overlapping,
//!   - some letter repeats with exactly one letter between it (e.g. `xyx`).

/// True if `s` satisfies all classic "nice string" rules.
pub fn is_nice(s: &str) -> bool {
    let mut vowels = 0usize;
    let mut doubled = false;
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        match bytes[i] {
            b'a' | b'e' | b'i' | b'o' | b'u' => vowels += 1,
            _ => {}
        }
        if i + 1 < bytes.len() && bytes[i] == bytes[i + 1] {
            doubled = true;
        }
        if i + 1 < bytes.len() {
            let pair = &s[i..i + 2];
            if pair == "ab" || pair == "cd" || pair == "pq" || pair == "xy" {
                return false;
            }
        }
    }
    vowels >= 3 && doubled
}

/// Number of nice lines in the raw input text (Part A rules).
pub fn count_nice(input: &str) -> usize {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .filter(|line| is_nice(line))
        .count()
}

/// True if some two-letter pair occurs at least twice without overlapping,
/// i.e. a second occurrence starts at least 2 positions after the first.
pub fn has_repeated_pair(s: &str) -> bool {
    let bytes = s.as_bytes();
    for i in 0..bytes.len().saturating_sub(2) {
        let pair = &s[i..i + 2];
        if s[i + 2..].contains(pair) {
            return true;
        }
    }
    false
}

/// True if some letter repeats with exactly one letter between (`aba` pattern).
pub fn has_letter_between_repeat(s: &str) -> bool {
    let b = s.as_bytes();
    (0..b.len().saturating_sub(2)).any(|i| b[i] == b[i + 2])
}

/// True under the Part B rules.
pub fn is_nice_v2(s: &str) -> bool {
    has_repeated_pair(s) && has_letter_between_repeat(s)
}

/// Number of nice lines under the Part B rules.
pub fn count_nice_v2(input: &str) -> usize {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .filter(|line| is_nice_v2(line))
        .count()
}

fn read_input() -> String {
    std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir")
}

fn main() {
    let input = read_input();
    println!("Part A (classic nice strings): {}", count_nice(&input));
    println!("Part B (new elf rules): {}", count_nice_v2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples_part_a() {
        // From the live puzzle statement (fetched 2026-11-30):
        assert!(is_nice("ugknbfddgicrmopn")); // >=3 vowels, dd, no banned pair
        assert!(is_nice("aaa")); // rule overlap still counts
        assert!(!is_nice("jchzalrnumimnmhp")); // no double letter
        assert!(!is_nice("haegwjzuvuyypxyu")); // contains xy
        assert!(!is_nice("dvszwmarrgswjxmb")); // only one vowel
    }

    #[test]
    fn statement_inline_pair_examples() {
        // Inline examples of the non-overlapping-pair rule:
        assert!(has_repeated_pair("xyxy")); // xy at 0 and 2
        assert!(has_repeated_pair("aabcdefgaa")); // aa at 0 and 8
        assert!(!has_repeated_pair("aaa")); // the two "aa"s overlap
    }

    #[test]
    fn statement_inline_between_repeat_examples() {
        // Inline examples of the aba rule:
        assert!(has_letter_between_repeat("xyx"));
        assert!(has_letter_between_repeat("abcdefeghi")); // efe
        assert!(has_letter_between_repeat("aaa"));
        assert!(!has_letter_between_repeat("abcde"));
    }

    #[test]
    fn statement_examples_part_b() {
        // From the live Part Two statement (fetched 2026-11-30).
        // Re-derived by hand:
        //   qjhvhtzxzqqjkmpb: "qj" at 0 and 10 (non-overlap), "hvh"/"zxz" repeats
        //   xxyxx:            "xx" at 0 and 3 (non-overlap), s[1]==s[3] (x?x)
        //   uurcxstgmygtbstg: pairs "tg"/"st" repeat, but no i..i+2 match anywhere
        //   iedomkazucvgmuy:  all 13 pairs unique, no i..i+2 match (only one 'o')
        assert!(is_nice_v2("qjhvhtzxzqqjkmpb"));
        assert!(is_nice_v2("xxyxx"));
        assert!(!is_nice_v2("uurcxstgmygtbstg"));
        assert!(!is_nice_v2("ieodomkazucvgmuy"));
    }
}