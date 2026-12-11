use std::env;
use std::fs;

/// Play the marble game and return the winning (highest) score.
///
/// Circle is an arena-based circular doubly-linked list where the node index
/// equals the marble value, so inserts/removes are O(1) — essential for the
/// Part B scale (millions of marbles).
fn high_score(num_players: usize, last_marble: usize) -> usize {
    let n = last_marble + 1;
    let mut nxt = vec![0usize; n];
    let mut prv = vec![0usize; n];
    // Marble 0 is placed; it is its own clockwise/counterclockwise neighbor.
    let mut current = 0usize;
    let mut scores = vec![0usize; num_players];
    // Elf taking the upcoming turn; for marble m it is (m-1) % num_players.
    let mut player = 0usize;

    for marble in 1..=last_marble {
        if marble % 23 == 0 {
            // Special: keep this marble; remove the marble 7 counter-clockwise.
            let mut rm = current;
            for _ in 0..7 {
                rm = prv[rm];
            }
            scores[player] += marble + rm; // node index == marble value
            let a = prv[rm];
            let b = nxt[rm];
            nxt[a] = b;
            prv[b] = a;
            current = b; // marble immediately clockwise of the removed one
        } else {
            // Normal: place between the 1st and 2nd marble clockwise of current.
            let c1 = nxt[current];
            let c2 = nxt[c1];
            nxt[marble] = c2;
            prv[marble] = c1;
            nxt[c1] = marble;
            prv[c2] = marble;
            current = marble;
        }
        player = (player + 1) % num_players;
    }
    scores.into_iter().max().unwrap()
}

/// Parse "446 players; last marble is worth 71522 points".
fn parse_input(input: &str) -> (usize, usize) {
    let nums: Vec<usize> = input
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|t| t.parse().ok())
        .collect();
    (nums[0], nums[1])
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
    let (players, last_marble) = parse_input(&input);
    println!(
        "Part A (winning score): {}",
        high_score(players, last_marble)
    );
    println!(
        "Part B (winning score, 100x marbles): {}",
        high_score(players, last_marble * 100)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_scores() {
        assert_eq!(high_score(9, 25), 32);
        assert_eq!(high_score(10, 1618), 8317);
        assert_eq!(high_score(13, 7999), 146373);
        assert_eq!(high_score(17, 1104), 2764);
        assert_eq!(high_score(21, 6111), 54718);
        assert_eq!(high_score(30, 5807), 37305);
    }
}