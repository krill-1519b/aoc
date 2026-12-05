//! Day 9: Explosives in Cyberspace
//!
//! Re-derived from the live statement (fetched 2026-12-05): a file is compressed
//! with an experimental format; whitespace is ignored; a marker like `(10x2)`
//! means: take the subsequent 10 characters and repeat them 2 times, then resume
//! reading after the repeated data. Parentheses inside data referenced by a
//! marker are normal data, not markers. Six worked examples: `ADVENT` -> 6,
//! `A(1x5)BC` -> 7, `(3x3)XYZ` -> 9, `A(2x2)BCD(2x2)EFG` -> 11,
//! `(6x1)(1x3)A` -> 6, `X(8x2)(3x3)ABCY` -> 18.
//! Question, Part One: "What is the decompressed length of the file?"
//! Part Two (version two format, revealed after Part One, fetched 2026-12-05):
//! markers within decompressed data ARE decompressed recursively; same input,
//! different rule. Four worked examples: `(3x3)XYZ` -> 9,
//! `X(8x2)(3x3)ABCY` -> 20, `(27x12)(20x12)(13x14)(7x10)(1x12)A` -> 241920,
//! `(25x3)(3x3)ABC(2x3)XY(5x2)PQRSTX(18x9)(3x2)TWO(5x7)SEVEN` -> 445.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Decompressed length under the Part One rules: marker content is copied as
/// literal data even if it looks like markers; only text outside any marker's
/// data window starts a new marker. The output itself is never materialized.
fn decompressed_length(data: &[u8]) -> u64 {
    let mut i = 0usize;
    let mut out = 0u64;
    while i < data.len() {
        if data[i] == b'(' {
            // Marker: `(digits x digits)`.
            let close = data[i..]
                .iter()
                .position(|&b| b == b')')
                .expect("unterminated marker");
            let inner = &data[i + 1..i + close];
            let sp = inner.iter().position(|&b| b == b'x').expect("marker needs x");
            let span = std::str::from_utf8(&inner[..sp]).expect("digits").parse::<usize>().unwrap();
            let repeat = std::str::from_utf8(&inner[sp + 1..]).expect("digits").parse::<usize>().unwrap();
            out += span as u64 * repeat as u64;
            i = i + close + 1 + span;
        } else {
            out += 1;
            i += 1;
        }
    }
    out
}

/// Version two: markers found inside a marker's data window are themselves
/// decompressed (recursively). Computes the same length without materializing
/// any bytes.
fn decompressed_length_v2(data: &[u8], start: usize, end: usize) -> u64 {
    let mut i = start;
    let mut out = 0u64;
    while i < end {
        if data[i] == b'(' {
            let close = data[i..end]
                .iter()
                .position(|&b| b == b')')
                .expect("unterminated marker");
            let inner = &data[i + 1..i + close];
            let sp = inner.iter().position(|&b| b == b'x').expect("marker needs x");
            let span = std::str::from_utf8(&inner[..sp]).expect("digits").parse::<usize>().unwrap();
            let repeat = std::str::from_utf8(&inner[sp + 1..]).expect("digits").parse::<usize>().unwrap();
            // The marker applies to the next `span` bytes of SOURCE text, and
            // those bytes are decompressed on every one of the `repeat` copies.
            out += (decompressed_length_v2(data, i + close + 1, i + close + 1 + span) as u64) * repeat as u64;
            i = i + close + 1 + span;
        } else {
            out += 1;
            i += 1;
        }
    }
    out
}

fn load_input() -> String {
    let here = env::current_dir().ok();
    let manifest: Option<PathBuf> = env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from);
    let candidates: Vec<Option<PathBuf>> = vec![
        Some(PathBuf::from("input.txt")),
        manifest.map(|m| m.join("input.txt")),
        here.map(|d| d.join("input.txt")),
    ];
    for candidate in &candidates {
        if let Some(path) = candidate {
            if let Ok(text) = fs::read_to_string(path) {
                return text.trim_end().to_string();
            }
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    println!(
        "Part A (decompressed length of the file) : {}",
        decompressed_length(input.as_bytes())
    );
    println!(
        "Part B (version two decompressed length) : {}",
        decompressed_length_v2(input.as_bytes(), 0, input.len())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every example printed in the Part One statement, verbatim.
    #[test]
    fn statement_examples() {
        assert_eq!(decompressed_length(b"ADVENT"), 6);
        assert_eq!(decompressed_length(b"A(1x5)BC"), 7);
        assert_eq!(decompressed_length(b"(3x3)XYZ"), 9);
        assert_eq!(decompressed_length(b"A(2x2)BCD(2x2)EFG"), 11);
        assert_eq!(decompressed_length(b"(6x1)(1x3)A"), 6);
        assert_eq!(decompressed_length(b"X(8x2)(3x3)ABCY"), 18);
    }

    /// All four examples printed in the Part Two statement, verbatim. Version
    /// two differs only in that markers inside a marker's data window recurse.
    #[test]
    fn part_two_statement_examples() {
        let f = |b: &[u8]| decompressed_length_v2(b, 0, b.len());
        assert_eq!(f(b"(3x3)XYZ"), 9);
        assert_eq!(f(b"X(8x2)(3x3)ABCY"), 20);
        assert_eq!(f(b"(27x12)(20x12)(13x14)(7x10)(1x12)A"), 241920);
        assert_eq!(
            f(b"(25x3)(3x3)ABC(2x3)XY(5x2)PQRSTX(18x9)(3x2)TWO(5x7)SEVEN"),
            445
        );
    }

    /// Same source text, both rules: a file without nested-eligible markers
    /// gives identical lengths under version one and version two.
    #[test]
    fn flat_files_agree_across_versions() {
        let flat: Vec<&[u8]> =
            vec![b"ADVENT", b"A(1x5)BC", b"A(2x2)BCD(2x2)EFG"];
        for s in &flat {
            assert_eq!(
                decompressed_length(s),
                decompressed_length_v2(s, 0, s.len())
            );
        }
    }
}