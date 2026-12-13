use std::collections::{HashSet, HashMap};
use std::fs;
use std::path::Path;

fn parse(input: &str) -> Vec<(isize, isize)> {
    input
        .lines()
        .enumerate()
        .filter(|(_, l)| l.trim().chars().any(|c| c == '#'))
        .flat_map(|(y, l)| {
            l.trim()
                .chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(x, _)| (x as isize, y as isize))
        })
        .collect()
}

/// Simulate `cycles` steps over `dim`-dimensional coordinates (extra dims stay 0).
/// `active` is the set of active coordinates; neighbors differ by at most 1 in
/// every dimension (2^dim - 1 neighbors).
fn simulate(active: &HashSet<[isize; 4]>, cycles: usize, dim: usize) -> HashSet<[isize; 4]> {
    let mut active = active.clone();
    for _ in 0..cycles {
        // Candidate cubes: active ones plus everything adjacent to them.
        let mut candidates: HashMap<[isize; 4], usize> = HashMap::new();
        for &coord in &active {
            for delta in deltas(dim) {
                let next: [_; 4] = std::array::from_fn(|i| coord[i] + delta[i]);
                *candidates.entry(next).or_default() += 1;
            }
        }
        let mut next_active = HashSet::new();
        for (coord, &n_active_neighbors) in &candidates {
            let is_active = active.contains(coord);
            let stays = if is_active {
                n_active_neighbors == 2 || n_active_neighbors == 3
            } else {
                n_active_neighbors == 3
            };
            if stays {
                next_active.insert(*coord);
            }
        }
        active = next_active;
    }
    active
}

/// All 3^dim - 1 neighbor deltas for `dim` active dimensions.
fn deltas(dim: usize) -> Vec<[isize; 4]> {
    let n = 3usize.pow(dim as u32);
    (0..n)
        .filter_map(|code| {
            let mut delta = [0isize; 4];
            let mut c = code;
            for i in 0..dim {
                delta[i] = match c % 3 {
                    0 => 0,
                    1 => 1,
                    _ => -1,
                };
                c /= 3;
            }
            if delta.iter().any(|&d| d != 0) {
                Some(delta)
            } else {
                None
            }
        })
        .collect()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let cells = parse(&input);

    let active3: HashSet<[isize; 4]> =
        cells.iter().map(|&(x, y)| [x, y, 0, 0]).collect();
    println!("Part A (active cubes after 6 cycles, 3D) : {}", simulate(&active3, 6, 3).len());

    let active4: HashSet<[isize; 4]> =
        cells.iter().map(|&(x, y)| [x, y, 0, 0]).collect();
    println!("Part B (active cubes after 6 cycles, 4D) : {}", simulate(&active4, 6, 4).len());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = ".#.\n..#\n###\n";

    #[test]
    fn part_a_example() {
        let active: HashSet<[isize; 4]> =
            parse(EXAMPLE).iter().map(|&(x, y)| [x, y, 0, 0]).collect();
        assert_eq!(simulate(&active, 6, 3).len(), 112);
    }

    #[test]
    fn part_b_example() {
        // Statement's part two: same initial state in 4D -> 848 after 6 cycles.
        let active: HashSet<[isize; 4]> =
            parse(EXAMPLE).iter().map(|&(x, y)| [x, y, 0, 0]).collect();
        assert_eq!(simulate(&active, 6, 4).len(), 848);
    }
}