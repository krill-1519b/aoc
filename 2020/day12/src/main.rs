use std::fs;
use std::path::Path;

fn parse(input: &str) -> Vec<(char, i64)> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let l = l.trim();
            (l.chars().next().unwrap(), l[1..].parse().unwrap())
        })
        .collect()
}

/// Part A: ship with a facing direction; Manhattan distance from origin.
fn manhattan_ship(instructions: &[(char, i64)]) -> i64 {
    // facing: 0=E, 1=N, 2=W, 3=S
    let mut facing = 0usize;
    let (mut x, mut y) = (0i64, 0i64);
    let deltas = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    for &(action, value) in instructions {
        match action {
            'N' => y += value,
            'S' => y -= value,
            'E' => x += value,
            'W' => x -= value,
            'L' => facing = (facing + (value as usize / 90)) % 4,
            'R' => facing = (facing + 4 - (value as usize / 90) % 4) % 4,
            'F' => {
                x += deltas[facing].0 * value;
                y += deltas[facing].1 * value;
            }
            other => panic!("unknown action {other}"),
        }
    }
    x.abs() + y.abs()
}

/// Part B: waypoint (starts E10 N1); L/R rotate waypoint around ship;
/// F moves the ship toward the waypoint value times. Manhattan distance.
fn manhattan_waypoint(instructions: &[(char, i64)]) -> i64 {
    let (mut wx, mut wy) = (10i64, 1i64); // waypoint offset from ship
    let (mut x, mut y) = (0i64, 0i64);
    for &(action, value) in instructions {
        match action {
            'N' => wy += value,
            'S' => wy -= value,
            'E' => wx += value,
            'W' => wx -= value,
            'L' | 'R' => {
                let turns = (value / 90) as i64;
                for _ in 0..((turns % 4).abs()) {
                    if action == 'L' {
                        // counter-clockwise: (x, y) -> (-y, x)
                        (wx, wy) = (-wy, wx);
                    } else {
                        // clockwise: (x, y) -> (y, -x)
                        (wx, wy) = (wy, -wx);
                    }
                }
            }
            'F' => {
                x += wx * value;
                y += wy * value;
            }
            other => panic!("unknown action {other}"),
        }
    }
    x.abs() + y.abs()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let instructions = parse(&input);
    println!("Part A (Manhattan distance, ship) : {}", manhattan_ship(&instructions));
    println!("Part B (Manhattan distance, waypoint) : {}", manhattan_waypoint(&instructions));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "F10\nN3\nF7\nR90\nF11\n";

    #[test]
    fn part_a_example() {
        assert_eq!(manhattan_ship(&parse(EXAMPLE)), 25);
    }

    #[test]
    fn part_b_example() {
        // Statement's part two: waypoint rules end at Manhattan distance 286.
        assert_eq!(manhattan_waypoint(&parse(EXAMPLE)), 286);
    }
}