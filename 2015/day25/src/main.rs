//! Day 25: Let It Snow.
//!
//! Santa's weather machine wants "the code at row R, column C". The codes are
//! written onto an infinite sheet along ascending anti-diagonals: diagonal 1
//! is (1,1); diagonal 2 is (2,1) then (1,2); diagonal 3 is (3,1),(2,2),(1,3);
//! etc. The 1st code is 20151125 and every later code is
//! `(previous * 252533) % 33554393`. Both the step count and the target row/C
//! are re-derived from the live statement rather than recalled.
//!
//! Because the recurrence is purely multiplicative, the code at step `n` is
//! exactly `FIRST * MULTIPLIER^(n-1) % MOD`, computable by binary modular
//! exponentiation instead of iterating `n` times (n reaches ~1.8e7 here).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

const FIRST_CODE: u64 = 20151125;
const MULTIPLIER: u64 = 252533;
const MODULUS: u64 = 33554393;

/// Multiply two residues safely (operands stay below `m`).
fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// Binary modular exponentiation: `base^exp % m`.
fn mod_pow(base: u64, exp: u64, m: u64) -> u64 {
    let mut result: u64 = 1;
    let mut b = base % m;
    let mut e = exp;
    while e > 0 {
        if e & 1 == 1 {
            result = mul_mod(result, b, m);
        }
        b = mul_mod(b, b, m);
        e >>= 1;
    }
    result
}

/// 1-based fill-order step landing on cell (row, col).
///
/// Cell (r,c) sits on diagonal `k = r + c - 1`, which holds `k` cells and is
/// traversed from (k,1) up to (1,k). Cells before diagonal `k` total
/// `1 + 2 + … + (k-1) = (k-1)*k/2`; within the diagonal, (r,c) is the
/// `col`-th element. So `n = (k-1)*k/2 + col`.
fn step_index(row: u64, col: u64) -> u64 {
    let k = row + col - 1;
    (k - 1) * k / 2 + col
}

/// The machine code stored at grid cell (row, col).
fn code_at(row: u64, col: u64) -> u64 {
    let n = step_index(row, col);
    let power = mod_pow(MULTIPLIER, n - 1, MODULUS);
    mul_mod(FIRST_CODE % MODULUS, power, MODULUS)
}

/// Pull `(row, column)` out of the console message, e.g.
/// "...Enter the code at row 3010, column 3019."
fn parse_grid_position(input: &str) -> Option<(u64, u64)> {
    let tokens: Vec<String> = input
        .split_whitespace()
        .map(|t| {
            t.to_lowercase()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
        })
        .filter(|t| !t.is_empty())
        .collect();

    let mut row = None;
    let mut col = None;
    for w in tokens.windows(2) {
        match w[0].as_str() {
            "row" => row = w[1].parse().ok(),
            "column" => col = w[1].parse().ok(),
            _ => {}
        }
    }
    Some((row?, col?))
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
    match parse_grid_position(&input) {
        Some((row, col)) => {
            println!(
                "Part A (code at row {}, column {}) : {}",
                row,
                col,
                code_at(row, col)
            );
        }
        None => {
            eprintln!("could not find 'row N, column M' in the input");
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worked example from the statement: 20151125 * 252533 = 5088824049625,
    /// remainder 31916031 mod 33554393, which lands at (2,1).
    #[test]
    fn second_code_worked_example() {
        assert_eq!(code_at(2, 1), 31916031);
    }

    /// First code sits at (1,1) with exponent 0.
    #[test]
    fn first_code_identity() {
        assert_eq!(code_at(1, 1), 20151125);
    }

    /// Every cell of the scrap-of-manual grid printed in the statement must
    /// reproduce exactly. Rows/columns are 1-based in the statement's table.
    #[test]
    fn reproduces_statement_grid() {
        const GRID: [[u64; 6]; 6] = [
            [20151125, 18749137, 17289845, 30943339, 10071777, 33511524],
            [31916031, 21629792, 16929656, 7726640, 15514188, 4041754],
            [16080970, 8057251, 1601130, 7981243, 11661866, 16474243],
            [24592653, 32451966, 21345942, 9380097, 10600672, 31527494],
            [77061, 17552253, 28094349, 6899651, 9250759, 31663883],
            [33071741, 6796745, 25397450, 24659492, 1534922, 27995004],
        ];
        for (r, row_vals) in GRID.iter().enumerate() {
            for (c, &expected) in row_vals.iter().enumerate() {
                assert_eq!(
                    code_at((r + 1) as u64, (c + 1) as u64),
                    expected,
                    "cell ({}, {})",
                    r + 1,
                    c + 1
                );
            }
        }
    }

    /// Statement: the 12th code is written to row 4, column 2.
    #[test]
    fn twelfth_code_position() {
        assert_eq!(step_index(4, 2), 12);
    }

    /// Statement: the 15th code is written to row 1, column 5.
    #[test]
    fn fifteenth_code_position() {
        assert_eq!(step_index(1, 5), 15);
    }

    #[test]
    fn parse_real_message() {
        assert_eq!(
            parse_grid_position(
                "To continue, please consult the code grid in the manual. \
                 Enter the code at row 3010, column 3019."
            ),
            Some((3010, 3019))
        );
    }
}