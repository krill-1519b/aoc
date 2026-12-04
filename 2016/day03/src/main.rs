//! Day 3: Squares With Three Sides
//!
//! Re-derived from the live statement: each line lists the three side
//! lengths of a claimed triangle. "In a valid triangle, the sum of any two
//! sides must be larger than the remaining side"; the printed example
//! `5 10 25` is impossible because `5 + 10` is not larger than `25`.
//!
//! Part One: how many of the listed triangles are possible?
//!
//! Part Two (live statement): triangles are "specified in groups of three
//! vertically" — "Each set of three numbers in a column specifies a
//! triangle. Rows are unrelated." So every 3 consecutive input lines yield
//! one triangle per column (three triangles total). Printed example:
//!
//! ```text
//! 101 301 501
//! 102 302 502
//! 103 303 503
//! 201 401 601
//! 202 402 602
//! 203 403 603
//! ```

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Strict triangle inequality: the sum of ANY two sides must be LARGER
/// than the remaining one (so `a + b > c`, or equivalently the largest
/// side being strictly smaller than the sum of the other two).
fn is_possible(a: i64, b: i64, c: i64) -> bool {
    a + b > c && a + c > b && b + c > a
}

/// Parse "a b c" lines into side-length triples. Blank lines are skipped.
fn triangles(input: &str) -> Result<Vec<(i64, i64, i64)>, String> {
    let mut out = Vec::new();
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let nums: Result<Vec<i64>, _> =
            line.split_whitespace().map(|tok| tok.parse()).collect();
        let [a, b, c] = nums
            .map_err(|e| format!("bad number ({e}) in line {:?}", line))?
            .as_slice()
            .try_into()
            .map_err(|_| format!("expected exactly 3 sides in line {:?}", line))?;
        out.push((a, b, c));
    }
    Ok(out)
}

/// Part One: count the listed rows whose triple forms a real triangle.
fn possible_row_triangles(input: &str) -> Result<usize, String> {
    Ok(triangles(input)?
        .iter()
        .filter(|&&(a, b, c)| is_possible(a, b, c))
        .count())
}

/// Part Two: read the rows in groups of three; within each group, each
/// COLUMN's three values specify one triangle (so 3 triangles per group).
fn possible_column_triangles(input: &str) -> Result<usize, String> {
    let tris = triangles(input)?;
    if tris.len() % 3 != 0 {
        return Err(format!("expected a multiple of 3 rows, got {}", tris.len()));
    }
    let mut count = 0;
    for chunk in tris.chunks_exact(3) {
        for col in 0..3 {
            // side number of each row for this column
            let s = |t: &(i64, i64, i64)| match col {
                0 => t.0,
                1 => t.1,
                _ => t.2,
            };
            if is_possible(s(&chunk[0]), s(&chunk[1]), s(&chunk[2])) {
                count += 1;
            }
        }
    }
    Ok(count)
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
            return text;
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    let (part_a, part_b) = match (
        possible_row_triangles(&input),
        possible_column_triangles(&input),
    ) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(err), _) | (_, Err(err)) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    println!("Part A (possible row triangles) : {part_a}");
    println!("Part B (possible column triangles) : {part_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement example: "`5 10 25` ... is impossible, because `5 + 10`
    /// is not larger than `25`."
    #[test]
    fn five_ten_twenty_five_is_impossible() {
        assert!(!is_possible(5, 10, 25));
        assert_eq!(possible_row_triangles("5 10 25").unwrap(), 0);
    }

    /// Definition check from the statement rule ("the sum of any two
    /// sides must be larger than the remaining side"): 3+4 > 5,
    /// 3+5 > 4, 4+5 > 3 — all strictly larger.
    #[test]
    fn three_four_five_is_possible() {
        assert!(is_possible(3, 4, 5));
        assert_eq!(possible_row_triangles("3 4 5").unwrap(), 1);
    }

    /// "larger", not "at least": degenerate 1 + 1 >?= 2 fails.
    #[test]
    fn degenerate_sum_equals_third_side_fails() {
        assert!(!is_possible(1, 1, 2));
    }

    /// Mixed listing as counted per row.
    #[test]
    fn counts_row_by_row() {
        // only 3 4 5 survives
        let input = "5 10 25\n3 4 5\n1 1 2\n7 8 9\n";
        assert_eq!(possible_row_triangles(input).unwrap(), 2);
    }

    /// A trailing blank line adds nothing.
    #[test]
    fn trailing_newline_is_ignored() {
        assert_eq!(possible_row_triangles("5 10 25\n").unwrap(), 0);
    }

    /// Wrong column count is reported, not silently dropped.
    #[test]
    fn wrong_column_count_errors() {
        assert!(triangles("1 2").is_err());
        assert!(triangles("1 2 3 4").is_err());
    }

    /// Statement Part Two example: two blocks of three rows; every block's
    /// three column-triangles are arithmetically possible
    /// (e.g. 101+102 > 103), so all six count.
    #[test]
    fn part_two_statement_example_is_six() {
        let input = "101 301 501\n\
                     102 302 502\n\
                     103 303 503\n\
                     201 401 601\n\
                     202 402 602\n\
                     203 403 603\n";
        assert_eq!(possible_column_triangles(input).unwrap(), 6);
    }

    /// Per-column verdicts within one block: column 0 gives `7,5,1`
    /// (1 + 5 is not larger than 7), column 1 gives the equilateral
    /// `1,1,1` (possible), column 2 gives `8,6,2` (2 + 6 is not larger
    /// than 8) — so exactly one triangle counts.
    #[test]
    fn part_two_counts_columns_independently() {
        let input = "7 1 8\n5 1 6\n1 1 2\n";
        assert_eq!(possible_column_triangles(input).unwrap(), 1);
    }

    /// The same rows under Part One's reading: every ROW is degenerate or
    /// worse (`7+1 <= 8`, `5+1 <= 6`, `1+1 <= 2`), so none count.
    #[test]
    fn part_one_reading_of_same_rows_differs() {
        let input = "7 1 8\n5 1 6\n1 1 2\n";
        assert_eq!(possible_row_triangles(input).unwrap(), 0);
    }

    /// Row count must be a multiple of 3 for the vertical grouping.
    #[test]
    fn part_two_rejects_non_multiple_of_three_rows() {
        assert!(possible_column_triangles("1 1 1\n2 2 2\n").is_err());
        assert!(possible_column_triangles("").unwrap_or(0) == 0);
    }
}