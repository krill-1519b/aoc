use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn parse_groups(input: &str) -> Vec<Vec<&str>> {
    input
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(|block| block.lines().filter(|l| !l.trim().is_empty()).collect())
        .collect()
}

/// Part A: per group, questions anyone answered yes; sum the counts.
fn sum_anyone_yes(groups: &[Vec<&str>]) -> usize {
    groups
        .iter()
        .map(|group| {
            let mut set = HashSet::new();
            for person in group {
                for c in person.trim().chars() {
                    set.insert(c);
                }
            }
            set.len()
        })
        .sum()
}

/// Part B: per group, questions everyone answered yes; sum the counts.
fn sum_everyone_yes(groups: &[Vec<&str>]) -> usize {
    groups
        .iter()
        .map(|group| {
            let mut set: Option<HashSet<char>> = None;
            for person in group {
                let s: HashSet<char> = person.trim().chars().collect();
                set = Some(match set {
                    None => s,
                    Some(prev) => prev.intersection(&s).copied().collect(),
                });
            }
            set.map_or(0, |s| s.len())
        })
        .sum()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let groups = parse_groups(&input);
    println!("Part A (sum of any-yes counts) : {}", sum_anyone_yes(&groups));
    println!("Part B (sum of all-yes counts) : {}", sum_everyone_yes(&groups));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
abc

a
b
c

ab
ac

a
a
a
a

b
";

    #[test]
    fn part_a_example() {
        assert_eq!(sum_anyone_yes(&parse_groups(EXAMPLE)), 11);
    }

    #[test]
    fn part_b_example() {
        // Same five groups; only questions all members of a group answered:
        // group1: 3, group2: 0, group3: 1 (a), group4: 1 (a), group5: 1 (b) -> 6
        assert_eq!(sum_everyone_yes(&parse_groups(EXAMPLE)), 6);
    }
}