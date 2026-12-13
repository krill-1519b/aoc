use std::fs;
use std::path::Path;

/// Decode a boarding pass like "FBFBBFFRLR" into its seat ID (row * 8 + col).
fn seat_id(pass: &str) -> u32 {
    let (row_s, col_s) = pass.split_at(7);
    let row = row_s.chars().fold(0u32, |acc, c| acc * 2 + if c == 'B' { 1 } else { 0 });
    let col = col_s.chars().fold(0u32, |acc, c| acc * 2 + if c == 'R' { 1 } else { 0 });
    row * 8 + col
}

fn parse(input: &str) -> Vec<u32> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| seat_id(l.trim()))
        .collect()
}

/// Part A: highest seat ID.
fn max_seat_id(ids: &[u32]) -> u32 {
    *ids.iter().max().unwrap()
}

/// Part B: the seat ID missing from the list whose two neighbours are present.
fn my_seat_id(ids: &[u32]) -> u32 {
    let max = ids.iter().max().unwrap();
    let min = ids.iter().min().unwrap();
    let mut present = vec![false; (max - min + 1) as usize];
    for &id in ids {
        present[(id - min) as usize] = true;
    }
    for (i, &p) in present.iter().enumerate() {
        if !p && i > 0 && i + 1 < present.len() {
            return min + i as u32;
        }
    }
    panic!("no missing seat found");
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let ids = parse(&input);
    println!("Part A (highest seat ID) : {}", max_seat_id(&ids));
    println!("Part B (my seat ID) : {}", my_seat_id(&ids));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seat_id_examples() {
        // All four passes printed in the statement.
        assert_eq!(seat_id("FBFBBFFRLR"), 357); // row 44, col 5
        assert_eq!(seat_id("BFFFBBFRRR"), 567); // row 70, col 7
        assert_eq!(seat_id("FFFBBBFRRR"), 119); // row 14, col 7
        assert_eq!(seat_id("BBFFBBFRLL"), 820); // row 102, col 4
    }
}