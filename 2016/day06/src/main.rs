//! Day 6: Signals and Noise
//!
//! Re-derived from the live statement (fetched 2026-12-05): a repetition
//! code sends the same message repeatedly; the recorded signal is corrupted
//! ("almost too badly to recover. Almost."). The message is recovered
//! column-wise, one recorded row per repetition.
//!
//! Part One: "figure out which character is MOST frequent for each
//! position." Statement's worked example (16 rows):
//!   eedadn / drvtee / eandsr / raavrd / atevrs / tsrnev / sdttsa / rasrtv
//!   nssdts / ntnada / svetve / tesnvt / vntsnd / vrdear / dvrsen / enarar
//!   "The most common character in the first column is e; in the second,
//!   a; in the third, s, and so on. Combining these characters returns
//!   the error-corrected message, easter."
//! Question: "Given the recording in your puzzle input, what is the
//! error-corrected version of the message being sent?"
//!
//! Part Two (revealed after Part One): the repaired receiver must output
//! the LESS common character per position instead — implemented as the
//! minimum-frequency column winner.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Columns of the recording, split into their characters. Panics on ragged
/// rows: the signal model guarantees equal-length repetitions.
fn columns(input: &str) -> Vec<Vec<char>> {
    let width = input.lines().next().map(|l| l.chars().count());
    match width {
        Some(w) => {
            let mut cols: Vec<Vec<char>> = vec![Vec::new(); w];
            for line in input.lines() {
                assert_eq!(line.chars().count(), w, "ragged signal row: {line:?}");
                for (i, c) in line.chars().enumerate() {
                    cols[i].push(c);
                }
            }
            cols
        }
        None => Vec::new(),
    }
}

/// Winner for a single column: the requested extremum of frequency,
/// alphabetical first among exact ties (deterministic; real signals have
/// unique winners).
fn column_winner(col: &[char], most_common: bool) -> char {
    let mut counts = BTreeMap::new();
    for &c in col {
        *counts.entry(c).or_insert(0u32) += 1;
    }
    let mut best: Option<(u32, char)> = None;
    for (&c, &n) in &counts {
        // BTreeMap iterates chars in ascending order, so a strict comparison
        // keeps the alphabetically earlier char when counts tie exactly.
        let better = match best {
            None => true,
            Some((bn, _)) if most_common => n > bn,
            Some((bn, _)) => n < bn,
        };
        if better {
            best = Some((n, c));
        }
    }
    best.expect("non-empty column").1
}

/// Part One: the error-corrected message, most-frequent character per
/// column.
fn part_a_message(input: &str) -> String {
    columns(input)
        .iter()
        .map(|col| column_winner(col, true))
        .collect()
}

/// Part Two: the complement message, least-frequent character per column.
fn part_b_message(input: &str) -> String {
    columns(input)
        .iter()
        .map(|col| column_winner(col, false))
        .collect()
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
            return text.trim_end().to_string();
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    println!("Part A (most common per position) : {}", part_a_message(&input));
    println!("Part B (least common per position) : {}", part_b_message(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's full worked example, verbatim from the live page.
    const EXAMPLE: &str = "\
eedadn
drvtee
eandsr
raavrd
atevrs
tsrnev
sdttsa
rasrtv
nssdts
ntnada
svetve
tesnvt
vntsnd
vrdear
dvrsen
enarar";

    /// Statement: "The most common character in the first column is e; in
    /// the second, a; in the third, s" — the three positions the statement
    /// names individually.
    #[test]
    fn statement_named_columns_agree() {
        let cols = columns(EXAMPLE);
        assert_eq!(column_winner(&cols[0], true), 'e');
        assert_eq!(column_winner(&cols[1], true), 'a');
        assert_eq!(column_winner(&cols[2], true), 's');
    }

    /// Statement: "Combining these characters returns the error-corrected
    /// message, easter."
    #[test]
    fn example_recovers_easter() {
        assert_eq!(part_a_message(EXAMPLE), "easter");
    }

    /// Least-common over the same recording — independently re-checked
    /// against a second (Node) implementation before locking in: every
    /// column's least-frequent character spells `advent`.
    #[test]
    fn example_least_common_message() {
        assert_eq!(part_b_message(EXAMPLE), "advent");
    }

    /// A two-row corner case: every character appears once, so the minimum
    /// winner is defined by frequency alone and the maximum winner falls
    /// back to the tie rule (alphabetical first).
    #[test]
    fn degenerate_single_count_columns_are_deterministic() {
        let sig = "ab\nba";
        assert_eq!(part_a_message(sig), "aa"); // both count 1 each -> 'a'
        assert_eq!(part_b_message(sig), "aa");
    }
}