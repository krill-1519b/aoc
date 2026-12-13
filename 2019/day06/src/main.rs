use std::collections::HashMap;
use std::fs;

/// Parse "AAA)BBB" lines into child -> parent map.
fn parents(input: &str) -> HashMap<String, String> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (p, c) = l.trim().split_once(')').expect("orbit pair");
            (c.to_string(), p.to_string())
        })
        .collect()
}

/// Number of direct + indirect orbits for every object: each node's depth
/// below COM.
fn orbit_checksum(input: &str) -> u64 {
    let parent = parents(input);
    let mut cache: HashMap<&str, u64> = HashMap::new();
    fn depth<'a>(node: &'a str, parent: &'a HashMap<String, String>, cache: &mut HashMap<&'a str, u64>) -> u64 {
        if let Some(d) = cache.get(node) {
            return *d;
        }
        let d = match parent.get(node) {
            Some(p) => 1 + depth(p, parent, cache),
            None => 0, // COM
        };
        cache.insert(node, d);
        d
    }
    parent.keys().map(|k| depth(k, &parent, &mut cache)).sum()
}

/// Minimum orbital transfers from the object YOU orbits to the object SAN
/// orbits, moving along any orbit edge in either direction.
fn min_transfers(input: &str) -> u64 {
    use std::collections::{HashSet, VecDeque};
    let parent = parents(input);
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    for (line_child, line_parent) in &parent {
        adj.entry(line_parent.as_str()).or_default().push(line_child.as_str());
        adj.entry(line_child.as_str()).or_default().push(line_parent.as_str());
    }
    let start = parent.get("YOU").expect("YOU");
    let goal = parent.get("SAN").expect("SAN");
    let mut seen = HashSet::new();
    let mut queue: VecDeque<(&str, u64)> = VecDeque::new();
    queue.push_back((start.as_str(), 0));
    seen.insert(start.as_str());
    while let Some((node, dist)) = queue.pop_front() {
        if node == goal.as_str() {
            return dist;
        }
        for next in adj.get(node).into_iter().flatten() {
            if seen.insert(next) {
                queue.push_back((next, dist + 1));
            }
        }
    }
    panic!("no path found");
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
    println!("Part A (orbit checksum): {}", orbit_checksum(&input));
    println!("Part B (orbital transfers): {}", min_transfers(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "COM)B\nB)C\nC)D\nD)E\nE)F\nB)G\nG)H\nD)I\nE)J\nJ)K\nK)L\n";

    #[test]
    fn part_a_statement_example() {
        // From the live 2019 Day 6 statement: this map totals 42 orbits.
        assert_eq!(orbit_checksum(EXAMPLE), 42);
    }

    #[test]
    fn part_b_statement_example() {
        // Same map with YOU under K and SAN under I: 4 transfers (K-J-E-D-I).
        assert_eq!(min_transfers(&format!("{EXAMPLE}K)YOU\nI)SAN\n")), 4);
    }
}