//! AoC 2015 Day 8 — "Matchsticks"
//!
//! Santa's list is a file of double-quoted string literals, one per line.
//! Only three escapes occur: `\\` (one backslash), `\"` (one double quote)
//! and `\xHH` (one character from its hex ASCII code).
//!
//! Part A: total characters of code for the literals minus total characters
//! in memory for their values.
//! Part B: each *code representation* (the raw line as written) is stored
//! back into a fresh C-style literal. Re-encoding every line adds the two
//! surrounding quotes plus one escape character per quote and per backslash
//! already present in the raw line; \xHH sequences stay plain text.

/// Measured properties of one quoted literal.
struct Literal {
    /// Raw length of the line as written in the file (outer quotes included).
    raw: usize,
    /// Length of the decoded in-memory string.
    mem: usize,
    /// Double-quote characters in the raw line (the outer pair always counts).
    raw_quotes: usize,
    /// Backslash characters in the raw line (every escape starts with one).
    raw_slashes: usize,
}

impl Literal {
    fn new(line: &str) -> Self {
        assert!(line.len() >= 2 && line.starts_with('"') && line.ends_with('"'));
        // In-memory length counts only the decoded interior characters.
        let bytes = &line.as_bytes()[1..line.len() - 1];
        let (mut mem, mut i) = (0usize, 0);
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => {
                    mem += 1;
                    // Skip the escape payload: two hex digits after `\x`,
                    // otherwise exactly one real character follows.
                    i += if bytes.get(i + 1) == Some(&b'x') { 4 } else { 2 };
                }
                _ => {
                    mem += 1;
                    i += 1;
                }
            }
        }
        Literal {
            raw: line.len(),
            mem,
            raw_quotes: line.bytes().filter(|&b| b == b'"').count(),
            raw_slashes: line.bytes().filter(|&b| b == b'\\').count(),
        }
    }
}

fn parse(input: &str) -> Vec<Literal> {
    input.lines().map(|line| Literal::new(line)).collect()
}

/// Part A: sum over all literals of code length minus in-memory length.
pub fn part_a(input: &str) -> u64 {
    parse(input)
        .iter()
        .map(|lit| lit.raw as u64 - lit.mem as u64)
        .sum()
}

/// Part B: characters gained when every raw line is wrapped into a new
/// literal: +2 for the surrounding quotes, +1 per pre-existing quote and
/// backslash that must itself be escaped.
pub fn part_b(input: &str) -> u64 {
    parse(input)
        .iter()
        .map(|lit| 2u64 + lit.raw_quotes as u64 + lit.raw_slashes as u64)
        .sum()
}

fn read_input() -> String {
    std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir")
}

fn main() {
    let input = read_input();
    println!("Part A (code length minus in-memory length): {}", part_a(&input));
    println!("Part B (chars added when re-encoding the code representations): {}", part_b(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_literals_part_a() {
        // The four example literals from the live puzzle statement
        // (re-fetched 2026-12-01): code lengths 2 + 5 + 10 + 6 = 23,
        // in-memory lengths 0 + 3 + 7 + 1 = 11, difference 23 - 11 = 12.
        let cases = [("\"\"", 2, 0), ("\"abc\"", 5, 3), ("\"aaa\\\"aaa\"", 10, 7), ("\"\\x27\"", 6, 1)];
        for (src, raw, mem) in cases {
            let lit = Literal::new(src);
            assert_eq!((lit.raw, lit.mem), (raw, mem), "literal: {src}");
        }
    }

    #[test]
    fn statement_example_total_part_a() {
        let file = "\"\"\n\"abc\"\n\"aaa\\\"aaa\"\n\"\\x27\"\n";
        assert_eq!(part_a(file), 12);
    }

    #[test]
    fn statement_reencode_deltas_part_b() {
        // Live Part Two statement: new literal lengths are 6, 9, 16 and 11
        // for the four examples above; gains 4 + 4 + 6 + 5 = 19, and
        // 42 - 23 = 19 confirms the totals.
        let cases = [("\"\"", 4), ("\"abc\"", 4), ("\"aaa\\\"aaa\"", 6), ("\"\\x27\"", 5)];
        for (src, gain) in cases {
            let lit = Literal::new(src);
            let new_len = lit.raw + 2 + lit.raw_quotes + lit.raw_slashes;
            assert_eq!(lit.raw + gain, new_len, "literal: {src}");
        }
        let file = "\"\"\n\"abc\"\n\"aaa\\\"aaa\"\n\"\\x27\"\n";
        assert_eq!(part_b(file), 19);
    }

    #[test]
    fn escapes_decoded_correctly() {
        assert_eq!(Literal::new("\"\\\\\"").mem, 1);
        assert_eq!(Literal::new("\"\\x00\"").mem, 1);
        assert_eq!(Literal::new("\"a\\\"b\\\\c\\xffd\"").mem, 7);
    }
}