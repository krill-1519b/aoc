use std::fs;
use std::path::Path;

/// Play `moves` crab-cup moves over a circular linked list indexed by label.
/// Returns the `next` array (next[label] = cup clockwise of label).
fn play(labels: &[usize], moves: usize) -> Vec<usize> {
    let max = *labels.iter().max().unwrap();
    let min = *labels.iter().min().unwrap();
    let mut next = vec![0; max + 1];
    for i in 0..labels.len() {
        next[labels[i]] = labels[(i + 1) % labels.len()];
    }
    let mut cur = labels[0];
    for _ in 0..moves {
        // The three cups immediately clockwise of the current cup.
        let a = next[cur];
        let b = next[a];
        let c = next[b];
        // Destination: current label minus one, wrapping below min to max,
        // skipping the picked-up cups.
        let mut dest = if cur == min { max } else { cur - 1 };
        while dest == a || dest == b || dest == c {
            dest = if dest == min { max } else { dest - 1 };
        }
        // Unlink the picked-up cups, then place them after the destination.
        next[cur] = next[c];
        let old = next[dest];
        next[dest] = a;
        next[c] = old;
        // New current cup: immediately clockwise of the old current.
        cur = next[cur];
    }
    next
}

/// Part A: labels clockwise after cup 1, as a string.
fn part_a(labels: &[usize]) -> String {
    let next = play(labels, 100);
    let mut s = String::new();
    let mut c = next[1];
    for _ in 0..labels.len() - 1 {
        s.push_str(&c.to_string());
        c = next[c];
    }
    s
}

/// Part B: product of the two labels clockwise after cup 1.
fn part_b(labels: &[usize], moves: usize) -> u64 {
    let next = play(labels, moves);
    let a = next[1];
    let b = next[a];
    (a as u64) * (b as u64)
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let labels: Vec<usize> = input.trim().chars().map(|c| c.to_digit(10).unwrap() as usize).collect();
    println!("Part A (order after 1) : {}", part_a(&labels));
    // Part B: nine cups plus labels up to one million, ten million moves.
    let big: Vec<usize> = labels.iter().copied().chain(10..=1_000_000).collect();
    println!("Part B (cup product) : {}", part_b(&big, 10_000_000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_a_example() {
        let labels: Vec<usize> = "389125467".chars().map(|c| c.to_digit(10).unwrap() as usize).collect();
        // Statement: after 10 moves the order is 92658374.
        let next = play(&labels, 10);
        let mut s = String::new();
        let mut c = next[1];
        for _ in 0..8 {
            s.push_str(&c.to_string());
            c = next[c];
        }
        assert_eq!(s, "92658374");
        // Statement: after 100 moves the order is 67384529.
        assert_eq!(part_a(&labels), "67384529");
    }

    #[test]
    fn part_b_example() {
        // Statement (Part Two): ten million moves with 1,000,000 cups gives
        // 934001 * 159792 = 149245887792.
        let labels: Vec<usize> = "389125467".chars().map(|c| c.to_digit(10).unwrap() as usize).collect();
        let big: Vec<usize> = labels.iter().copied().chain(10..=1_000_000).collect();
        assert_eq!(part_b(&big, 10_000_000), 149245887792);
    }
}