use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Parse "Player 1:\n...\n\nPlayer 2:\n..." into two decks (top card first).
fn parse(input: &str) -> (Vec<u32>, Vec<u32>) {
    let mut decks: Vec<Vec<u32>> = Vec::new();
    for block in input.split("\n\n") {
        let deck: Vec<u32> = block
            .lines()
            .filter(|l| !l.starts_with("Player"))
            .map(|l| l.trim().parse().unwrap())
            .collect();
        decks.push(deck);
    }
    (decks[0].clone(), decks[1].clone())
}

/// Winning player's score: bottom card * 1, next * 2, and so on.
fn score(deck: &[u32]) -> u64 {
    deck.iter()
        .rev()
        .enumerate()
        .map(|(i, &c)| c as u64 * (i as u64 + 1))
        .sum()
}

/// Part 1: plain Combat. Winner puts their card above the other on their bottom.
fn combat(p1: &[u32], p2: &[u32]) -> u64 {
    let mut d1: Vec<u32> = p1.to_vec();
    let mut d2: Vec<u32> = p2.to_vec();
    while !d1.is_empty() && !d2.is_empty() {
        let c1 = d1.remove(0);
        let c2 = d2.remove(0);
        if c1 > c2 {
            d1.push(c1);
            d1.push(c2);
        } else {
            d2.push(c2);
            d2.push(c1);
        }
    }
    score(if d1.is_empty() { &d2 } else { &d1 })
}

/// One game of Recursive Combat. Returns true if player 1 wins.
/// Repeated deck configurations end the game instantly with a win for player 1.
fn recursive(p1: &[u32], p2: &[u32]) -> bool {
    let mut d1: Vec<u32> = p1.to_vec();
    let mut d2: Vec<u32> = p2.to_vec();
    let mut seen: HashSet<(Vec<u32>, Vec<u32>)> = HashSet::new();
    loop {
        if d1.is_empty() {
            return false;
        }
        if d2.is_empty() {
            return true;
        }
        if !seen.insert((d1.clone(), d2.clone())) {
            return true; // player 1 wins the game instantly
        }
        let c1 = d1.remove(0);
        let c2 = d2.remove(0);
        let p1_wins = if d1.len() as u32 >= c1 && d2.len() as u32 >= c2 {
            // Sub-game: copies of the next c1 / c2 cards; the parent decks
            // are untouched.
            recursive(&d1[..c1 as usize], &d2[..c2 as usize])
        } else {
            c1 > c2
        };
        if p1_wins {
            d1.push(c1);
            d1.push(c2);
        } else {
            d2.push(c2);
            d2.push(c1);
        }
    }
}

/// Part 2: Recursive Combat, scored like Combat.
fn recursive_combat(p1: &[u32], p2: &[u32]) -> u64 {
    let mut d1: Vec<u32> = p1.to_vec();
    let mut d2: Vec<u32> = p2.to_vec();
    let mut seen: HashSet<(Vec<u32>, Vec<u32>)> = HashSet::new();
    loop {
        if d1.is_empty() {
            return score(&d2);
        }
        if d2.is_empty() {
            return score(&d1);
        }
        if !seen.insert((d1.clone(), d2.clone())) {
            return score(&d1); // player 1 wins the game instantly
        }
        let c1 = d1.remove(0);
        let c2 = d2.remove(0);
        let p1_wins = if d1.len() as u32 >= c1 && d2.len() as u32 >= c2 {
            recursive(&d1[..c1 as usize], &d2[..c2 as usize])
        } else {
            c1 > c2
        };
        if p1_wins {
            d1.push(c1);
            d1.push(c2);
        } else {
            d2.push(c2);
            d2.push(c1);
        }
    }
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let (p1, p2) = parse(&input);
    println!("Part A (combat score) : {}", combat(&p1, &p2));
    println!("Part B (recursive score) : {}", recursive_combat(&p1, &p2));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Player 1:
9
2
6
3
1

Player 2:
5
8
4
7
10
";

    #[test]
    fn part_a_example() {
        let (p1, p2) = parse(EXAMPLE);
        assert_eq!(combat(&p1, &p2), 306);
    }

    #[test]
    fn part_b_example() {
        // Statement (Part Two): the 9/2/6/3/1 game scores 291 for player 2.
        let (p1, p2) = parse(EXAMPLE);
        assert_eq!(recursive_combat(&p1, &p2), 291);
    }

    #[test]
    fn part_b_infinite_game() {
        // Statement: P1 43/19 vs P2 2/29/14 loops forever without the
        // repeat rule; with it player 1 wins holding 43, 19 -> 19*1 + 43*2.
        assert!(recursive(&[43, 19], &[2, 29, 14]));
        assert_eq!(recursive_combat(&[43, 19], &[2, 29, 14]), 19 + 43 * 2);
    }
}