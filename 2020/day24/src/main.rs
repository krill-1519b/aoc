use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Axial coordinates (q, r). Neighbors: e, se, sw, w, nw, ne.
const DIRS: [(i64, i64); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

/// Parse one direction string ("esenee") into a final (q, r) offset.
fn walk(line: &str) -> (i64, i64) {
    let mut pos = (0, 0);
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let (dq, dr, len) = match line.get(i..i + 2) {
            Some("se") => (0, 1, 2),
            Some("sw") => (-1, 1, 2),
            Some("nw") => (0, -1, 2),
            Some("ne") => (1, -1, 2),
            _ => match b[i] {
                b'e' => (1, 0, 1),
                b'w' => (-1, 0, 1),
                c => panic!("unexpected byte {}", c as char),
            },
        };
        pos.0 += dq;
        pos.1 += dr;
        i += len;
    }
    pos
}

/// Part A: number of black tiles after applying every flip once.
fn black_tiles(input: &str) -> usize {
    let mut black: HashSet<(i64, i64)> = HashSet::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let pos = walk(line.trim());
        if !black.insert(pos) {
            black.remove(&pos);
        }
    }
    black.len()
}

/// Part B: after `days` days of the replication rule, how many tiles are black?
fn black_after_days(input: &str, days: usize) -> usize {
    let mut black: HashSet<(i64, i64)> = HashSet::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let pos = walk(line.trim());
        if !black.insert(pos) {
            black.remove(&pos);
        }
    }
    for _ in 0..days {
        // Only tiles at most one step from a black tile can change.
        let mut candidates: HashSet<(i64, i64)> = black.clone();
        for &(q, r) in &black {
            for &(dq, dr) in &DIRS {
                candidates.insert((q + dq, r + dr));
            }
        }
        let mut next: HashSet<(i64, i64)> = HashSet::new();
        for tile in candidates {
            let neighbors = DIRS
                .iter()
                .filter(|&&(dq, dr)| black.contains(&(tile.0 + dq, tile.1 + dr)))
                .count();
            let is_black = black.contains(&tile);
            let new_state = if is_black {
                neighbors == 1 || neighbors == 2
            } else {
                neighbors == 2
            };
            if new_state {
                next.insert(tile);
            }
        }
        black = next;
    }
    black.len()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    println!("Part A (black tiles) : {}", black_tiles(&input));
    println!("Part B (after 100 days) : {}", black_after_days(&input, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
sesenwnenenewseeswwswswwnenewsewsw
neeenesenwnwwswnenewnwwsewnenwseswesw
seswneswswsenwwnwse
nwnwneseeswswnenewneswwnewseswneseene
swweswneswnenwsewnwneneseenw
eesenwseswswnenwswnwnwsewwnwsene
sewnenenenesenwsewnenwwwse
wenwwweseeeweswwwnwwe
wsweesenenewnwwnwsenewsenwwsesesenwne
neeswseenwwswnwswswnw
nenwswwsewswnenenewsenwsenwnesesenew
enewnwewneswsewnwswenweswnenwsenwsw
sweneswneswneneenwnewenewwneswswnese
swwesenesewenwneswnwwneseswwne
enesenwswwswneneswsenwnewswseenwsese
wnwnesenesenenwwnenwsewesewsesesew
nenewswnwewswnenesenwnesewesw
eneswnwswnwsenenwnwnwwseeswneewsenese
neswnwewnwnwseenwseesewsenwsweewe
wseweeenwnesenwwwswnew
";

    #[test]
    fn part_a_example() {
        assert_eq!(black_tiles(EXAMPLE), 10);
    }

    #[test]
    fn part_b_example() {
        // Statement (Part Two): Day 1: 15, Day 2: 12, Day 3: 25, Day 100: 2208.
        assert_eq!(black_after_days(EXAMPLE, 1), 15);
        assert_eq!(black_after_days(EXAMPLE, 2), 12);
        assert_eq!(black_after_days(EXAMPLE, 3), 25);
        assert_eq!(black_after_days(EXAMPLE, 100), 2208);
    }
}