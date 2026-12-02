use std::env;
use std::fs;

/// Index of each waypoint color in the repeating pattern `roygbv`.
fn color_index(c: char) -> Option<usize> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

/// Program instructions: one color character per step, whitespace ignored.
fn program(input: &str) -> Vec<char> {
    input
        .chars()
        .filter(|c| matches!(c, 'r' | 'o' | 'y' | 'g' | 'b' | 'v'))
        .collect()
}

/// Total distance the robot travels on the infinite `roygbv...` field.
/// The robot starts at position 0 (a red waypoint); each instruction moves it
/// strictly forward to the next waypoint of the indicated color.
fn travel_distance(input: &str) -> i64 {
    let mut pos: i64 = 0;
    let mut total: i64 = 0;
    for target in program(input).iter().filter_map(|c| color_index(*c)) {
        let d = ((target as i64 - pos) % 6 + 6) % 6;
        let d = if d == 0 { 6 } else { d };
        total += d;
        pos += d;
    }
    total
}

/// Part B: rearranged program — at each step take the available color whose
/// next waypoint is furthest ahead (greedy; distances of distinct colors from
/// one position are always distinct, so the choice is unambiguous).
fn rearranged_distance(input: &str) -> i64 {
    let mut counts = [0i64; 6];
    for t in program(input).iter().filter_map(|c| color_index(*c)) {
        counts[t] += 1;
    }
    let mut pos: i64 = 0;
    let mut total: i64 = 0;
    while counts.iter().any(|&n| n > 0) {
        let (d, t) = (0..6)
            .filter(|&t| counts[t] > 0)
            .map(|t| {
                let d = ((t as i64 - pos) % 6 + 6) % 6;
                (if d == 0 { 6 } else { d }, t)
            })
            .max()
            .unwrap();
        counts[t] -= 1;
        total += d;
        pos += d;
    }
    total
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
    println!("Part A (total travel distance): {}", travel_distance(&input));
    println!(
        "Part B (greedy-rearranged distance): {}",
        rearranged_distance(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obbvb_is_16() {
        assert_eq!(travel_distance("obbvb"), 16);
    }

    #[test]
    fn roygbv_is_11() {
        assert_eq!(travel_distance("roygbv"), 11);
    }

    #[test]
    fn vbgyor_is_30() {
        assert_eq!(travel_distance("vbgyor"), 30);
    }

    #[test]
    fn vvvvvv_is_35() {
        assert_eq!(travel_distance("vvvvvv"), 35);
    }

    #[test]
    fn empty_program_is_0() {
        assert_eq!(travel_distance(""), 0);
    }

    #[test]
    fn rybryb_rearranged_is_32() {
        assert_eq!(rearranged_distance("rybryb"), 32);
    }

    #[test]
    fn vrvbvg_rearranged_is_33() {
        assert_eq!(rearranged_distance("vrvbvg"), 33);
    }

    #[test]
    fn groovyyoyo_rearranged_is_55() {
        assert_eq!(rearranged_distance("groovyyoyo"), 55);
    }

    #[test]
    fn triple_pattern_rearranged_is_103() {
        assert_eq!(rearranged_distance("roygbvroygbvroygbv"), 103);
    }
}