use std::collections::HashMap;
use std::fs;

/// Sentiments parsed from the input text: `(giver, recipient) -> units`.
type SentimentMap = HashMap<(String, String), i64>;

const YOU: &str = "you";

fn parse_lines(input: &str) -> Result<(Vec<String>, SentimentMap), String> {
    let mut people: Vec<String> = Vec::new();
    let mut map: SentimentMap = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // "<Name> would <gain|lose> <N> happiness units by sitting next to <Name>."
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() != 11
            || words[1] != "would"
            || (words[2] != "gain" && words[2] != "lose")
            || words[3].parse::<u32>().is_err()
            || words[4] != "happiness"
            || words[5] != "units"
            || words[6] != "by"
            || words[7] != "sitting"
            || words[8] != "next"
            || words[9] != "to"
        {
            return Err(format!("unexpected line: {line}"));
        }
        let guest = words[10]
            .strip_suffix('.')
            .ok_or_else(|| format!("missing trailing period on line: {line}"))?;
        for name in [words[0], guest] {
            if !people.iter().any(|p| p == name) {
                people.push(name.to_string());
            }
        }
        let amount: i64 = if words[2] == "gain" {
            words[3].parse().map_err(|_| format!("bad number on line: {line}"))?
        } else {
            -(words[3].parse::<i64>().map_err(|_| format!("bad number on line: {line}"))?)
        };
        *map.entry((words[0].to_string(), guest.to_string())).or_insert(0) = amount;
    }
    Ok((people, map))
}

fn sentiment(map: &SentimentMap, a: &str, b: &str) -> i64 {
    map.get(&(a.to_string(), b.to_string())).copied().unwrap_or(0)
}

/// Sum of happiness contributions around the whole circular table.
/// Every neighbour pair contributes `sentiment(a,b) + sentiment(b,a)`.
fn table_happiness(order: &[&str], map: &SentimentMap) -> i64 {
    let mut total = 0;
    for idx in 0..order.len() {
        let next = (idx + 1) % order.len();
        total += sentiment(map, order[idx], order[next]);
        total += sentiment(map, order[next], order[idx]);
    }
    total
}

/// Advance `perm` to its next lexicographic permutation; returns false when
/// it already is the last one (input must be sorted ascending initially).
fn next_permutation(perm: &mut [&str]) -> bool {
    let n = perm.len();
    if n < 2 {
        return false;
    }
    let mut i = n - 2;
    while perm[i] >= perm[i + 1] {
        if i == 0 {
            return false;
        }
        i -= 1;
    }
    let mut j = n - 1;
    while perm[j] <= perm[i] {
        j -= 1;
    }
    perm.swap(i, j);
    perm[(i + 1)..].reverse();
    true
}

/// Best total over all circular seatings. Rotation symmetry is removed by
/// fixing one person at position 0 and permuting the remaining `n-1` guests
/// (`n <= 8`, plain enumeration suffices).
fn best_circular_seating(people: &[&str], map: &SentimentMap) -> i64 {
    let first = people[0];
    let mut perm: Vec<&str> = people[1..].to_vec();
    perm.sort_unstable();
    let mut best = i64::MIN;
    loop {
        let mut order = vec![first];
        order.extend_from_slice(&perm);
        best = best.max(table_happiness(&order, map));
        if !next_permutation(&mut perm) {
            break;
        }
    }
    best
}

fn solve_part_one(input: &str) -> i64 {
    let (people, map) = parse_lines(input).expect("invalid puzzle input");
    let names: Vec<&str> = people.iter().map(|s| s.as_str()).collect();
    best_circular_seating(&names, &map)
}

fn solve_part_two(input: &str) -> i64 {
    let (mut people, map) = parse_lines(input).expect("invalid puzzle input");
    people.push(YOU.to_string());
    // Every sentiment involving "you" is 0, which the default lookup already
    // provides — nothing else changes.
    let names: Vec<&str> = people.iter().map(|s| s.as_str()).collect();
    best_circular_seating(&names, &map)
}

fn load_input() -> String {
    let candidates = [
        std::path::PathBuf::from("input.txt"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt"),
    ];
    for path in candidates {
        if path.is_file() {
            return fs::read_to_string(path).expect("failed to read input.txt");
        }
    }
    panic!("input.txt not found next to cwd or crate root");
}

fn main() {
    let input = load_input();
    println!(
        "Part A (best circular seating) : {}",
        solve_part_one(&input)
    );
    println!(
        "Part B (best seating once you sit down too) : {}",
        solve_part_two(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATEMENT_EXAMPLE: &str = "\
Alice would gain 54 happiness units by sitting next to Bob.
Alice would lose 79 happiness units by sitting next to Carol.
Alice would lose 2 happiness units by sitting next to David.
Bob would gain 83 happiness units by sitting next to Alice.
Bob would lose 7 happiness units by sitting next to Carol.
Bob would lose 63 happiness units by sitting next to David.
Carol would lose 62 happiness units by sitting next to Alice.
Carol would gain 60 happiness units by sitting next to Bob.
Carol would gain 55 happiness units by sitting next to David.
David would gain 46 happiness units by sitting next to Alice.
David would lose 7 happiness units by sitting next to Bob.
David would gain 41 happiness units by sitting next to Carol.";

    // Example straight from the live puzzle statement, Part One: the optimal
    // seating (Alice–Bob–Carol–David) scores 330.
    #[test]
    fn part_one_statement_example_is_330() {
        assert_eq!(solve_part_one(STATEMENT_EXAMPLE), 330);
    }

    // Hand-checked: walk around the winning order A→B→C→D:
    // A↔B: 54+83, B↔C: -7+60, C↔D: 55+41, D↔A: -2+46 → 137+53+96+44 = 330.
    #[test]
    fn winning_order_contribution_breaks_down_correctly() {
        let (_people, map) = parse_lines(STATEMENT_EXAMPLE).unwrap();
        assert_eq!(table_happiness(&["Alice", "Bob", "Carol", "David"], &map), 330);
    }

    // Hand-checked three-guest case. Mutual edge totals: A-B = 10-2 = 8,
    // B-C = -4+6 = 2, C-A = 8-9 = -1.
    // Part one: every circular order of three people contains all three edges,
    // so the total is 8 + 2 - 1 = 9 regardless of order.
    // Part two: "you" insert at some point; the six distinct seatings (fixing
    // A) score 10, 1, 7, 10, 7, 10 — best seats you against the weakest edge,
    // e.g. A-B-C-you keeps A↔B (8) and B↔C (2) intact with zero through you.
    #[test]
    fn part_two_you_zeros_the_edges_you_touch() {
        let input = "\
Alice would gain 10 happiness units by sitting next to Bob.
Bob would lose 2 happiness units by sitting next to Alice.
Bob would lose 4 happiness units by sitting next to Carol.
Carol would gain 6 happiness units by sitting next to Bob.
Carol would gain 8 happiness units by sitting next to Alice.
Alice would lose 9 happiness units by sitting next to Carol.";
        assert_eq!(solve_part_one(input), 9);
        assert_eq!(solve_part_two(input), 10);
    }

    // Mirrored tables are equally good; permutation search must find both.
    #[test]
    fn reversed_order_scores_the_same() {
        let (_people, map) = parse_lines(STATEMENT_EXAMPLE).unwrap();
        assert_eq!(
            table_happiness(&["Alice", "David", "Carol", "Bob"], &map),
            table_happiness(&["Alice", "Bob", "Carol", "David"], &map)
        );
    }

    #[test]
    fn unknown_pairs_default_to_zero() {
        let (_people, map) = parse_lines("Ann would gain 3 happiness units by sitting next to Ben.").unwrap();
        assert_eq!(sentiment(&map, "Ann", "Ben"), 3);
        assert_eq!(sentiment(&map, "Ben", "Ann"), 0);
    }
}