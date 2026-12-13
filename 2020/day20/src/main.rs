use std::fs;
use std::path::Path;

pub struct Tile {
    pub id: u64,
    /// 8 orientations: 4 rotations of the tile and of its horizontal flip.
    pub variants: Vec<Vec<Vec<char>>>,
}

fn parse(input: &str) -> Vec<Tile> {
    let mut tiles = Vec::new();
    for block in input.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let mut lines = block.lines();
        let header = lines.next().unwrap();
        let id: u64 = header
            .trim()
            .trim_start_matches("Tile ")
            .trim_end_matches(':')
            .parse()
            .unwrap();
        let grid: Vec<Vec<char>> = lines
            .map(|l| l.trim().chars().collect::<Vec<char>>())
            .filter(|l: &Vec<char>| !l.is_empty())
            .collect();
        tiles.push(Tile { id, variants: orientations(&grid) });
    }
    tiles
}

fn rotate(g: &[Vec<char>]) -> Vec<Vec<char>> {
    let n = g.len();
    (0..n)
        .map(|c| (0..n).map(|r| g[n - 1 - r][c]).collect())
        .collect()
}

fn flip(g: &[Vec<char>]) -> Vec<Vec<char>> {
    g.iter().map(|row| row.iter().rev().copied().collect()).collect()
}

fn orientations(g: &[Vec<char>]) -> Vec<Vec<Vec<char>>> {
    let mut seen = Vec::new();
    let mut current = g.to_vec();
    for _ in 0..4 {
        for candidate in [current.clone(), flip(&current)] {
            if !seen.contains(&candidate) {
                seen.push(candidate);
            }
        }
        current = rotate(&current);
    }
    seen
}

fn top(g: &[Vec<char>]) -> String {
    g[0].iter().collect()
}
fn bottom(g: &[Vec<char>]) -> String {
    g[g.len() - 1].iter().collect()
}
fn left(g: &[Vec<char>]) -> String {
    g.iter().map(|row| row[0]).collect()
}
fn right(g: &[Vec<char>]) -> String {
    g.iter().map(|row| row[row.len() - 1]).collect()
}

fn edges_match(a: &str, b: &str) -> bool {
    a == b || a == &b.chars().rev().collect::<String>()
}

/// Assemble the tiles into an n x n grid. Returns (tile index, variant) per cell.
pub fn assemble(tiles: &[Tile], n: usize) -> Vec<(usize, usize)> {
    let mut placement = vec![(usize::MAX, usize::MAX); n * n];
    let mut used = vec![false; tiles.len()];
    if solve(tiles, n, &mut placement, &mut used, 0) {
        placement
    } else {
        panic!("no assembly found");
    }
}

fn solve(
    tiles: &[Tile],
    n: usize,
    placement: &mut [(usize, usize)],
    used: &mut [bool],
    pos: usize,
) -> bool {
    if pos == n * n {
        return true;
    }
    let r = pos / n;
    let c = pos % n;
    for ti in 0..tiles.len() {
        if used[ti] {
            continue;
        }
        for v in 0..tiles[ti].variants.len() {
            let g = &tiles[ti].variants[v];
            // Edge above must match the bottom edge of the tile above.
            if r > 0 {
                let (ati, av) = placement[pos - n];
                if !edges_match(&top(g), &bottom(&tiles[ati].variants[av])) {
                    continue;
                }
            }
            // Edge to the left must match the right edge of the tile to the left.
            if c > 0 {
                let (ati, av) = placement[pos - 1];
                if !edges_match(&left(g), &right(&tiles[ati].variants[av])) {
                    continue;
                }
            }
            placement[pos] = (ti, v);
            used[ti] = true;
            if solve(tiles, n, placement, used, pos + 1) {
                return true;
            }
            used[ti] = false;
        }
    }
    false
}

/// Part A: product of the four corner tile IDs.
fn corner_product(tiles: &[Tile], n: usize) -> u64 {
    let placement = assemble(tiles, n);
    let corners = [0, n - 1, n * (n - 1), n * n - 1];
    corners
        .iter()
        .map(|&pos| tiles[placement[pos].0].id)
        .product()
}

/// Assemble the tile interiors (borders removed) into one image.
fn build_image(tiles: &[Tile], placement: &[(usize, usize)], n: usize) -> Vec<Vec<char>> {
    let size = n * 8;
    let mut img = vec![vec!['.'; size]; size];
    for pos in 0..n * n {
        let (ti, vi) = placement[pos];
        let g = &tiles[ti].variants[vi];
        let (r, c) = (pos / n, pos % n);
        for ir in 1..9 {
            for ic in 1..9 {
                img[r * 8 + ir - 1][c * 8 + ic - 1] = g[ir][ic];
            }
        }
    }
    img
}

/// Sea monster: '#' positions in a 3x20 pattern (spaces are wildcards).
const MONSTER: [(usize, usize); 15] = [
    (0, 18),
    (1, 0), (1, 5), (1, 6), (1, 11), (1, 12), (1, 17), (1, 18), (1, 19),
    (2, 1), (2, 4), (2, 7), (2, 10), (2, 13), (2, 16),
];

/// Part B: number of '#' not part of a sea monster, over all orientations.
fn roughness(img: &[Vec<char>]) -> usize {
    let total_hash = img.iter().flatten().filter(|&&c| c == '#').count();
    let mut best = total_hash;
    for orientation in orientations(img) {
        let h = orientation.len();
        let w = orientation[0].len();
        let mut eaten = vec![vec![false; w]; h];
        let mut found = 0;
        for r in 0..h - 2 {
            for c in 0..w - 19 {
                if MONSTER
                    .iter()
                    .all(|&(dr, dc)| orientation[r + dr][c + dc] == '#')
                {
                    found += 1;
                    for &(dr, dc) in &MONSTER {
                        eaten[r + dr][c + dc] = true;
                    }
                }
            }
        }
        if found == 0 {
            continue;
        }
        let remaining = orientation
            .iter()
            .flatten()
            .zip(eaten.iter().flatten())
            .filter(|(&ch, &e)| ch == '#' && !e)
            .count();
        best = best.min(remaining);
    }
    best
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let tiles = parse(&input);
    let n = (tiles.len() as f64).sqrt() as usize;
    println!("Part A (corner IDs product) : {}", corner_product(&tiles, n));
    let placement = assemble(&tiles, n);
    let img = build_image(&tiles, &placement, n);
    println!("Part B (water roughness) : {}", roughness(&img));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Tile 2311:
..##.#..#.
##..#.....
#...##..#.
####.#...#
##.##.###.
##...#.###
.#.#.#..##
..#....#..
###...#.#.
..###..###

Tile 1951:
#.##...##.
#.####...#
.....#..##
#...######
.##.#....#
.###.#####
###.##.##.
.###....#.
..#.#..#.#
#...##.#..

Tile 1171:
####...##.
#..##.#..#
##.#..#.#.
.###.####.
..###.####
.##....##.
.#...####.
#.##.####.
####..#...
.....##...

Tile 1427:
###.##.#..
.#..#.##..
.#.##.#..#
#.#.#.##.#
....#...##
...##..##.
...#.#####
.#.####.#.
..#..###.#
..##.#..#.

Tile 1489:
##.#.#....
..##...#..
.##..##...
..#...#...
#####...#.
#..#.#.#.#
...#.#.#..
##.#...##.
..##.##.##
###.##.#..

Tile 2473:
#....####.
#..#.##...
#.##..#...
######.#.#
.#...#.#.#
.#########
.###.#..#.
########.#
##...##.#.
..###.#.#.

Tile 2971:
..#.#....#
#...###...
#.#.###...
##.##..#..
.#####..##
.#..####.#
#..#.#..#.
..####.###
..#.#.###.
...#.#.#.#

Tile 2729:
...#.#.#.#
####.#....
..#.#.....
....#..#.#
.##..##.#.
.#.####...
####.#.#..
##.####...
##..#.##..
#.##...##.

Tile 3079:
#.#.#####.
.#..######
..#.......
######....
####.#..#.
.#...#.##.
#.#####.##
..#.###...
..#.......
..#.###...
";

    #[test]
    fn part_a_example() {
        let tiles = parse(EXAMPLE);
        assert_eq!(corner_product(&tiles, 3), 20899048083289);
    }

    #[test]
    fn part_b_example() {
        // Statement: the example image's water roughness is 273.
        let tiles = parse(EXAMPLE);
        let placement = assemble(&tiles, 3);
        let img = build_image(&tiles, &placement, 3);
        assert_eq!(roughness(&img), 273);
    }
}