//! AoC 2015 Day 3 — "Perfectly Spherical Houses in a Vacuum"
//!
//! Part A: Santa alone walks an arrow string; count distinct visited houses.
//! Part B: Santa and Robo-Santa alternate moves from the same script; count
//! distinct houses either one visited. (Statement fetched after Part A acceptance.)

/// Number of distinct houses receiving at least one present for one walker path.
pub fn houses_visited(path: &str) -> usize {
    let mut visited = std::collections::HashSet::new();
    visited.insert((0i64, 0i64));
    let mut pos = (0i64, 0i64);
    for c in path.chars() {
        pos = match c {
            '^' => (pos.0 + 1, pos.1),
            'v' => (pos.0 - 1, pos.1),
            '>' => (pos.0, pos.1 + 1),
            '<' => (pos.0, pos.1 - 1),
            _ => pos, // ignore newlines/whitespace
        };
        visited.insert(pos);
    }
    visited.len()
}

/// Distinct houses visited by Santa and Robo-Santa alternating moves from one script.
pub fn robot_houses(script: &str) -> usize {
    let mut visited = std::collections::HashSet::new();
    let mut santa = (0i64, 0i64);
    let mut robo = (0i64, 0i64);
    visited.insert(santa); // both start at the origin
    for (i, c) in script.chars().enumerate() {
        let target = if i % 2 == 0 { &mut santa } else { &mut robo };
        *target = match c {
            '^' => (target.0 + 1, target.1),
            'v' => (target.0 - 1, target.1),
            '>' => (target.0, target.1 + 1),
            '<' => (target.0, target.1 - 1),
            _ => *target,
        };
        visited.insert(*target);
    }
    visited.len()
}

fn main() {
    let path = std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir");
    println!("Part A (houses): {}", houses_visited(&path));
    println!("Part B (with robot): {}", robot_houses(&path));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples() {
        assert_eq!(houses_visited(">"), 2);
        assert_eq!(houses_visited("^>v<"), 4);
        assert_eq!(houses_visited("^v^v^v^v^v"), 2);
    }

    #[test]
    fn robot_statement_examples() {
        assert_eq!(robot_houses("^v"), 3);
        assert_eq!(robot_houses("^>v<"), 3);
        assert_eq!(robot_houses("^v^v^v^v^v"), 11);
    }
}