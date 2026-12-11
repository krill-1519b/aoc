use std::env;
use std::fs;

/// Fully react a polymer: adjacent same-letter/opposite-case units annihilate.
/// Returns the remaining units as a string (stack order preserved).
fn reduce(polymer: &str) -> String {
    let mut stack: Vec<char> = Vec::new();
    for c in polymer.chars() {
        match stack.last() {
            Some(&top) if top != c && top.to_ascii_lowercase() == c.to_ascii_lowercase() => {
                stack.pop();
            }
            _ => stack.push(c),
        }
    }
    stack.into_iter().collect()
}

/// Part A: number of units remaining after full reaction.
fn remaining_units(polymer: &str) -> usize {
    reduce(polymer).len()
}

/// Part B: remove every unit of one type (both polarities), react, take the shortest.
fn shortest_after_removal(polymer: &str) -> usize {
    let mut types: Vec<char> = Vec::new();
    for c in polymer.chars() {
        let l = c.to_ascii_lowercase();
        if !types.contains(&l) {
            types.push(l);
        }
    }
    types
        .iter()
        .map(|&t| {
            let stripped: String = polymer
                .chars()
                .filter(|c| c.to_ascii_lowercase() != t)
                .collect();
            reduce(&stripped).len()
        })
        .min()
        .unwrap_or(0)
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
    let polymer = input.trim();
    println!("Part A (remaining units): {}", remaining_units(polymer));
    println!(
        "Part B (shortest after removal): {}",
        shortest_after_removal(polymer)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_reactions() {
        assert_eq!(reduce("aA"), "");
        assert_eq!(reduce("abBA"), "");
        assert_eq!(reduce("abAB"), "abAB");
        assert_eq!(reduce("aabAAB"), "aabAAB");
        assert_eq!(remaining_units("dabAcCaCBAcCcaDA"), 10);
    }

    #[test]
    fn example_shortest_after_removal() {
        assert_eq!(shortest_after_removal("dabAcCaCBAcCcaDA"), 4);
    }
}