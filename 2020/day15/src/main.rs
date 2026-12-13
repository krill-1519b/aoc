use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn parse(input: &str) -> Vec<u32> {
    input
        .trim()
        .split(',')
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().parse().unwrap())
        .collect()
}

/// The number spoken at turn `target` (1-based), given starting numbers.
fn play(starting: &[u32], target: usize) -> u32 {
    if target <= starting.len() {
        return starting[target - 1];
    }
    // last1: most recent turn a number was spoken; last2: second-most-recent.
    let mut last1: HashMap<u32, usize> = HashMap::new();
    let mut last2: HashMap<u32, usize> = HashMap::new();
    for (i, &n) in starting.iter().enumerate() {
        if let Some(&prev_turn) = last1.get(&n) {
            last2.insert(n, prev_turn);
        }
        last1.insert(n, i + 1);
    }
    let mut prev = *starting.last().unwrap();
    for turn in starting.len() + 1..=target {
        let spoken: u32 = match last2.get(&prev) {
            Some(&t2) => (last1[&prev] - t2) as u32,
            None => 0,
        };
        prev = spoken;
        if let Some(&t1) = last1.get(&prev) {
            last2.insert(prev, t1);
        }
        last1.insert(prev, turn);
    }
    prev
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let starting = parse(&input);
    println!("Part A (2020th number spoken) : {}", play(&starting, 2020));
    println!("Part B (30000000th number spoken) : {}", play(&starting, 30_000_000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        // All examples printed in the statement.
        assert_eq!(play(&parse("0,3,6"), 2020), 436);
        assert_eq!(play(&parse("1,3,2"), 2020), 1);
        assert_eq!(play(&parse("2,1,3"), 2020), 10);
        assert_eq!(play(&parse("1,2,3"), 2020), 27);
        assert_eq!(play(&parse("2,3,1"), 2020), 78);
        assert_eq!(play(&parse("3,2,1"), 2020), 438);
        assert_eq!(play(&parse("3,1,2"), 2020), 1836);
    }

    #[test]
    fn part_b_examples() {
        // Statement's part-two examples (30000000th number).
        assert_eq!(play(&parse("0,3,6"), 30_000_000), 175594);
        assert_eq!(play(&parse("3,2,1"), 30_000_000), 18);
        assert_eq!(play(&parse("3,1,2"), 30_000_000), 362);
    }
}