//! Day 2: Corruption Checksum
//!
//! Re-derived from the live statement (Part One): the spreadsheet consists
//! of rows of numbers; for each row take the difference between its largest
//! and smallest value, and the checksum is the sum over all rows. Worked
//! example printed in the statement: rows `5 1 9 5` / `7 5 3` / `2 4 6 8`
//! give differences 8, 4 and 6 — checksum `8 + 4 + 6 = 18`.
//!
//! Part Two (live statement): "find the only two numbers in each row where
//! one evenly divides the other — that is, where the result of the division
//! operation is a whole number … find those numbers on each line, divide
//! them, and add up each line's result." Worked example printed in the
//! statement: rows `5 9 2 8` / `9 4 7 3` / `3 8 6 5` give 4, 3 and 2 — sum
//! `4 + 3 + 2 = 9`.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Parse one whitespace-separated row of integers.
fn parse_row(row: &str) -> Result<Vec<u64>, &'static str> {
    let mut nums = Vec::new();
    for tok in row.split_whitespace() {
        match tok.parse::<u64>() {
            Ok(n) => nums.push(n),
            Err(_) => return Err("non-numeric token"),
        }
    }
    if nums.is_empty() {
        return Err("empty row");
    }
    Ok(nums)
}

/// Sum over every row of (max − min). Returns None on malformed input.
fn checksum(input: &str) -> Option<u64> {
    let mut total = 0u64;
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let row = parse_row(line).ok()?;
        total += row.iter().max()? - row.iter().min()?;
    }
    Some(total)
}

/// Sum over every row of the result of dividing its unique evenly-dividing
/// pair (Part Two). A row must contain exactly one ordered pair (i, j),
/// i ≠ j, with v[i] ≠ 0 and v[j] % v[i] == 0; anything else yields None.
fn even_division_sum(input: &str) -> Option<u64> {
    let mut total = 0u64;
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let row = parse_row(line).ok()?;
        let mut found: Option<u64> = None;
        for (i, &numerator_candidates) in row.iter().enumerate() {
            for (j, &cand) in row.iter().enumerate() {
                if i == j || numerator_candidates == 0 {
                    continue;
                }
                if cand % numerator_candidates == 0 {
                    match found {
                        None => found = Some(cand / numerator_candidates),
                        Some(_) => return None, // ambiguous row
                    }
                }
            }
        }
        total += found?; // no evenly-dividing pair in the row
    }
    Some(total)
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
        "Part A (checksum: sum of per-row max−min) : {}",
        checksum(&input).expect("malformed spreadsheet input")
    );
    println!(
        "Part B (sum of each row's even division) : {}",
        even_division_sum(&input).expect("no unique even division per row")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // The spreadsheet exactly as printed in the live puzzle statement:
    // differences 8, 4 and 6 → checksum 18.
    #[test]
    fn statement_example() {
        assert_eq!(
            checksum("5 1 9 5\n7 5 3\n2 4 6 8"),
            Some(18)
        );
    }

    #[test]
    fn single_value_rows_differ_by_zero() {
        assert_eq!(checksum("4\n42\n42 4 42"), Some(38));
    }

    #[test]
    fn tabs_and_mixed_separators_are_rows_of_numbers() {
        assert_eq!(checksum("5\t1 9,\n7 5 3\n2 4 6 8"), None); // stray ','
        assert_eq!(checksum("5\t1\t9\t5\n7 5 3\n2 4 6 8"), Some(18));
    }

    #[test]
    fn empty_spreadsheet_is_zero_and_bad_rows_rejected() {
        assert_eq!(checksum(""), Some(0));
        assert_eq!(checksum("\n  \n"), Some(0));
        assert_eq!(checksum("5 1 x 9"), None);
        assert_eq!(checksum("5 -1 9"), None); // negative values outside u64 domain
    }

    // The spreadsheet exactly as printed in the live Part Two statement:
    // 8÷2 = 4, 9÷3 = 3, 6÷3 = 2 → sum 9.
    #[test]
    fn part_two_statement_example() {
        assert_eq!(even_division_sum("5 9 2 8\n9 4 7 3\n3 8 6 5"), Some(9));
    }

    #[test]
    fn part_two_rejects_missing_or_ambiguous_pairs() {
        // No pair divides evenly; multiple valid ordered pairs (2|4, 2|8, 4|8);
        // a duplicated value makes both orderings divide each other.
        assert_eq!(even_division_sum("7 11"), None);
        assert_eq!(even_division_sum("2 4 8"), None);
        assert_eq!(even_division_sum("4 4"), None);
    }

    // Real puzzle input: 16 tab-separated rows of 16 values each.
    #[test]
    fn real_input_anchors() {
        let raw = fs::read_to_string("input.txt").expect("input.txt next to the crate");
        let data: &str = &raw;
        assert_eq!(data.lines().count(), 16);
        assert_eq!(checksum(data), Some(21_845));
        assert_eq!(even_division_sum(data), Some(191));
    }
}