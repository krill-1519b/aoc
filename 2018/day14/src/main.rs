use std::env;
use std::fs;

/// Builds the recipe scoreboard until it holds at least `until` entries.
/// Starts [3, 7] with the two Elves on those recipes; each round appends
/// the digits of the two current scores' sum, then each Elf steps forward
/// 1 + their current score, wrapping around.
fn scoreboard(until: usize) -> Vec<u8> {
    let mut scores: Vec<u8> = vec![3, 7];
    let mut elf_a = 0usize;
    let mut elf_b = 1usize;
    while scores.len() < until {
        let sum = scores[elf_a] as u16 + scores[elf_b] as u16;
        if sum >= 10 {
            scores.push((sum / 10) as u8);
            scores.push((sum % 10) as u8);
        } else {
            scores.push(sum as u8);
        }
        elf_a = (elf_a + 1 + scores[elf_a] as usize) % scores.len();
        elf_b = (elf_b + 1 + scores[elf_b] as usize) % scores.len();
    }
    scores
}

/// The ten recipe scores immediately after the first `n` recipes:
/// indices n..n+10 of the scoreboard.
fn next_ten(n: usize) -> String {
    let scores = scoreboard(n + 10);
    scores[n..n + 10].iter().map(|d| d.to_string()).collect()
}

/// Number of recipes to the left of the first appearance of `digits` on
/// the scoreboard (i.e. the index where the sequence starts). Generates
/// rounds until the pattern's end passes the appended digits.
fn recipes_before(digits: &str) -> usize {
    const MAX_RECIPES: usize = 50_000_000;
    let pattern: Vec<u8> = digits
        .chars()
        .map(|c| c.to_digit(10).expect("digits only") as u8)
        .collect();
    let mut scores: Vec<u8> = vec![3, 7];
    let mut elf_a = 0usize;
    let mut elf_b = 1usize;
    let pl = pattern.len();
    // Index of the last digit of each candidate window, scanned once per
    // position: a round appends one or two recipes, so several windows can
    // complete per round and every one must be checked.
    let mut next_end = pl - 1;
    while scores.len() < MAX_RECIPES {
        let sum = scores[elf_a] as u16 + scores[elf_b] as u16;
        if sum >= 10 {
            scores.push((sum / 10) as u8);
            scores.push((sum % 10) as u8);
        } else {
            scores.push(sum as u8);
        }
        elf_a = (elf_a + 1 + scores[elf_a] as usize) % scores.len();
        elf_b = (elf_b + 1 + scores[elf_b] as usize) % scores.len();
        let n = scores.len();
        while next_end < n {
            if &scores[next_end + 1 - pl..=next_end] == pattern.as_slice() {
                return next_end + 1 - pl;
            }
            next_end += 1;
        }
    }
    panic!("pattern {:?} never appeared", digits);
}

fn load_input() -> String {
    let candidates = [
        "input.txt".to_string(),
        format!("{}/input.txt", env!("CARGO_MANIFEST_DIR")),
    ];
    for path in &candidates {
        if let Ok(s) = fs::read_to_string(path) {
            return s;
        }
    }
    eprintln!("error: no input.txt found (looked in cwd and manifest dir)");
    std::process::exit(1);
}

fn main() {
    let input = load_input();
    let trimmed = input.trim();
    let n: usize = trimmed.parse().expect("input must be a number");
    println!("Part A (ten recipes after {}): {}", n, next_ten(n));
    println!("Part B (recipes left of {}): {}", trimmed, recipes_before(trimmed));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_two_elves() {
        assert_eq!(scoreboard(2), vec![3, 7]);
    }

    #[test]
    fn first_round_appends_sum_digits() {
        // 3 + 7 = 10 creates recipes 1 and 0.
        assert_eq!(scoreboard(4), vec![3, 7, 1, 0]);
    }

    #[test]
    fn statement_examples() {
        assert_eq!(next_ten(9), "5158916779");
        assert_eq!(next_ten(5), "0124515891");
        assert_eq!(next_ten(18), "9251071085");
        assert_eq!(next_ten(2018), "5941429882");
    }

    #[test]
    fn part2_statement_examples() {
        assert_eq!(recipes_before("51589"), 9);
        assert_eq!(recipes_before("01245"), 5);
        assert_eq!(recipes_before("92510"), 18);
        assert_eq!(recipes_before("59414"), 2018);
    }
}