use std::fs;
use std::path::Path;

fn parse(input: &str) -> (i64, Vec<(i64, i64)>) {
    let mut lines = input.lines().filter(|l| !l.trim().is_empty());
    let timestamp: i64 = lines.next().unwrap().trim().parse().unwrap();
    let buses: Vec<(i64, i64)> = lines
        .next()
        .unwrap()
        .trim()
        .split(',')
        .enumerate()
        .filter_map(|(i, s)| {
            if s == "x" {
                None
            } else {
                Some((s.parse().unwrap(), i as i64))
            }
        })
        .collect();
    (timestamp, buses)
}

/// Part A: earliest bus after the timestamp; ID * wait minutes.
fn part_a(timestamp: i64, buses: &[(i64, i64)]) -> i64 {
    buses
        .iter()
        .map(|&(id, _)| (id, (id - timestamp % id) % id))
        .min_by_key(|&(_, wait)| wait)
        .map(|(id, wait)| id * wait)
        .unwrap()
}

/// Part B: smallest t >= 0 with (t + offset) divisible by each bus ID.
/// Sequential CRT; i128 keeps the arithmetic safe.
fn part_b(buses: &[(i64, i64)]) -> i128 {
    let mut t: i128 = 0;
    let mut step: i128 = 1;
    for &(id, offset) in buses {
        let id = id as i128;
        // need t + step*k ≡ -offset (mod id); brute-force k in 0..id
        let want = (-offset as i128).rem_euclid(id);
        let mut k = 0;
        while (t + step * k).rem_euclid(id) != want {
            k += 1;
        }
        t += step * k;
        step *= id;
    }
    t
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let (timestamp, buses) = parse(&input);
    println!("Part A (bus ID * wait) : {}", part_a(timestamp, &buses));
    println!("Part B (earliest departure timestamp) : {}", part_b(&buses));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "939\n7,13,x,x,59,x,31,19\n";

    #[test]
    fn part_a_example() {
        let (ts, buses) = parse(EXAMPLE);
        assert_eq!(part_a(ts, &buses), 295);
    }

    #[test]
    fn part_b_examples() {
        // All examples printed in the part-two statement.
        let cases = [
            ("7,13,x,x,59,x,31,19", 1068781i128),
            ("17,x,13,19", 3417),
            ("67,7,59,61", 754018),
            ("67,x,7,59,61", 779210),
            ("67,7,x,59,61", 1261476),
            ("1789,37,47,1889", 1202161486),
        ];
        for (list, expected) in cases {
            let buses: Vec<(i64, i64)> = list
                .split(',')
                .enumerate()
                .filter_map(|(i, s)| {
                    if s == "x" {
                        None
                    } else {
                        Some((s.parse().unwrap(), i as i64))
                    }
                })
                .collect();
            assert_eq!(part_b(&buses), expected, "list {list}");
        }
    }
}