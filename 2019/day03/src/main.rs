use std::collections::HashMap;
use std::fs;

type Pt = (i64, i64);

/// Trace one wire path; map each visited grid point to the fewest steps
/// taken to reach it (the central port maps to 0).
fn wire_path(spec: &str) -> HashMap<Pt, i64> {
    let mut seen = HashMap::new();
    seen.insert((0, 0), 0);
    let mut pos: Pt = (0, 0);
    let mut steps = 0;
    for seg in spec.trim().split(',') {
        let (dir, len) = seg.split_at(1);
        let len: i64 = len.parse().expect("segment length");
        let (dx, dy) = match dir {
            "U" => (0, 1),
            "D" => (0, -1),
            "L" => (-1, 0),
            "R" => (1, 0),
            other => panic!("unknown direction {other}"),
        };
        for _ in 0..len {
            pos = (pos.0 + dx, pos.1 + dy);
            steps += 1;
            seen.entry(pos).or_insert(steps);
        }
    }
    seen
}

fn intersections(w1: &str, w2: &str) -> Vec<Pt> {
    let a = wire_path(w1);
    let b = wire_path(w2);
    a.keys()
        .filter(|p| **p != (0, 0) && b.contains_key(p))
        .copied()
        .collect()
}

fn closest_distance(input: &str) -> i64 {
    let mut lines = input.lines().filter(|l| !l.trim().is_empty());
    let w1 = lines.next().expect("wire 1");
    let w2 = lines.next().expect("wire 2");
    intersections(w1, w2)
        .iter()
        .map(|(x, y)| x.abs() + y.abs())
        .min()
        .expect("at least one intersection")
}

fn fewest_combined_steps(input: &str) -> i64 {
    let mut lines = input.lines().filter(|l| !l.trim().is_empty());
    let a = wire_path(lines.next().expect("wire 1"));
    let b = wire_path(lines.next().expect("wire 2"));
    a.iter()
        .filter(|(p, _)| **p != (0, 0))
        .filter_map(|(p, s1)| b.get(p).map(|s2| s1 + s2))
        .min()
        .expect("at least one intersection")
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
    println!(
        "Part A (closest intersection distance): {}",
        closest_distance(&input)
    );
    println!(
        "Part B (fewest combined steps): {}",
        fewest_combined_steps(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples() {
        // From the live 2019 Day 3 statement.
        assert_eq!(
            closest_distance("R8,U5,L5,D3\nU7,R6,D4,L4\n"),
            6
        );
        assert_eq!(
            closest_distance("R75,D30,R83,U83,L12,D49,R71,U7,L72\nU62,R66,U55,R34,D71,R55,D58,R83\n"),
            159
        );
        assert_eq!(
            closest_distance("R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51\nU98,R91,D20,R16,D67,R40,U7,R15,U6,R7\n"),
            135
        );
    }

    #[test]
    fn part_two_statement_examples() {
        // From the live 2019 Day 3 Part Two statement.
        assert_eq!(fewest_combined_steps("R8,U5,L5,D3\nU7,R6,D4,L4\n"), 30);
        assert_eq!(
            fewest_combined_steps("R75,D30,R83,U83,L12,D49,R71,U7,L72\nU62,R66,U55,R34,D71,R55,D58,R83\n"),
            610
        );
        assert_eq!(
            fewest_combined_steps("R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51\nU98,R91,D20,R16,D67,R40,U7,R15,U6,R7\n"),
            410
        );
    }
}