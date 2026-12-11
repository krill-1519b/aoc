use std::collections::HashMap;
use std::env;
use std::fs;

/// Count how many box IDs contain a letter appearing exactly `k` times.
fn ids_with_exact_count(ids: &[String], k: usize) -> usize {
    ids.iter()
        .filter(|id| {
            let mut counts: HashMap<char, usize> = HashMap::new();
            for c in id.chars() {
                *counts.entry(c).or_default() += 1;
            }
            counts.values().any(|&v| v == k)
        })
        .count()
}

/// Part A: (# IDs with a letter exactly twice) * (# IDs with a letter exactly three times).
fn checksum(ids: &[String]) -> usize {
    ids_with_exact_count(ids, 2) * ids_with_exact_count(ids, 3)
}

/// Part B: the pair differing in exactly one position; return their common letters.
fn common_letters(ids: &[String]) -> Option<String> {
    for (i, a) in ids.iter().enumerate() {
        for b in &ids[i + 1..] {
            if a.len() != b.len() {
                continue;
            }
            let diff: Vec<usize> = a
                .chars()
                .zip(b.chars())
                .enumerate()
                .filter(|&(_, (x, y))| x != y)
                .map(|(p, _)| p)
                .collect();
            if diff.len() == 1 {
                let keep: String = a
                    .chars()
                    .enumerate()
                    .filter(|(p, _)| *p != diff[0])
                    .map(|(_, c)| c)
                    .collect();
                return Some(keep);
            }
        }
    }
    None
}

fn load_ids() -> Vec<String> {
    let candidates = [
        "input.txt".to_string(),
        format!("{}/input.txt", env!("CARGO_MANIFEST_DIR")),
    ];
    for path in &candidates {
        if let Ok(s) = fs::read_to_string(path) {
            return s.lines().map(str::to_string).collect();
        }
    }
    eprintln!("error: no input.txt found (looked in cwd and manifest dir)");
    std::process::exit(1);
}

fn main() {
    let ids = load_ids();
    println!("Part A (checksum): {}", checksum(&ids));
    match common_letters(&ids) {
        Some(s) => println!("Part B (common letters): {s}"),
        None => println!("Part B (common letters): none"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn example_checksum() {
        let ex = ids(&[
            "abcdef", "bababc", "abbcde", "abcccd", "aabcdd", "abcdee", "ababab",
        ]);
        assert_eq!(ids_with_exact_count(&ex, 2), 4);
        assert_eq!(ids_with_exact_count(&ex, 3), 3);
        assert_eq!(checksum(&ex), 12);
    }

    #[test]
    fn example_common_letters() {
        let ex = ids(&[
            "abcde", "fghij", "klmno", "pqrst", "fguij", "axcye", "wvxyz",
        ]);
        assert_eq!(common_letters(&ex).as_deref(), Some("fgij"));
    }
}