use std::fs;
use std::path::Path;

struct Policy {
    min: usize,
    max: usize,
    letter: char,
}

fn parse(input: &str) -> Vec<(Policy, String)> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (policy, password) = l.split_once(':').unwrap();
            let (range, letter) = policy.split_once(' ').unwrap();
            let (min, max) = range.split_once('-').unwrap();
            (
                Policy {
                    min: min.parse().unwrap(),
                    max: max.parse().unwrap(),
                    letter: letter.trim().chars().next().unwrap(),
                },
                password.trim().to_string(),
            )
        })
        .collect()
}

/// Part A: count passwords where the letter appears between min and max times.
fn count_valid(entries: &[(Policy, String)]) -> usize {
    entries
        .iter()
        .filter(|(p, pw)| {
            let n = pw.chars().filter(|&c| c == p.letter).count();
            p.min <= n && n <= p.max
        })
        .count()
}

/// Part B: exactly one of the two 1-based positions must contain the letter.
fn count_valid_positions(entries: &[(Policy, String)]) -> usize {
    entries
        .iter()
        .filter(|(p, pw)| {
            let at = |pos: usize| pw.chars().nth(pos - 1) == Some(p.letter);
            at(p.min) ^ at(p.max)
        })
        .count()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let entries = parse(&input);
    println!("Part A (valid passwords, occurrence policy) : {}", count_valid(&entries));
    println!("Part B (valid passwords, position policy) : {}", count_valid_positions(&entries));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1-3 a: abcde\n1-3 b: cdefg\n2-9 c: ccccccccc\n";

    #[test]
    fn part_a_example() {
        assert_eq!(count_valid(&parse(EXAMPLE)), 2);
    }

    #[test]
    fn part_b_example() {
        // Statement: 1-3 a valid, 1-3 b invalid, 2-9 c invalid -> 1 valid.
        assert_eq!(count_valid_positions(&parse(EXAMPLE)), 1);
    }
}