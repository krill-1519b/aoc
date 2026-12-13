use std::fs;
use std::path::Path;

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().chars().collect())
        .collect()
}

/// Trees encountered following slope (right, down) from the top-left corner.
/// The pattern repeats horizontally with the row's own width.
fn trees(grid: &[Vec<char>], right: usize, down: usize) -> usize {
    let width = grid[0].len();
    let mut count = 0;
    let mut x = 0usize;
    let mut y = 0usize;
    while y < grid.len() {
        if grid[y][x % width] == '#' {
            count += 1;
        }
        x += right;
        y += down;
    }
    count
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let grid = parse(&input);
    println!("Part A (trees, right 3 down 1) : {}", trees(&grid, 3, 1));
    let product: i64 = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
        .iter()
        .map(|&(r, d)| trees(&grid, r, d) as i64)
        .product();
    println!("Part B (product over five slopes) : {}", product);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
..##.......
#...#...#..
.#....#..#.
..#.#...#.#
.#...##..#.
..#.##.....
.#.#.#....#
.#........#
#.##...#...
#...##....#
.#..#...#.#
";

    #[test]
    fn part_a_example() {
        assert_eq!(trees(&parse(EXAMPLE), 3, 1), 7);
    }

    #[test]
    fn part_b_example() {
        // Statement (part two): slopes (1,1),(3,1),(5,1),(7,1),(1,2) -> 2*7*3*4*7 = 336
        let grid = parse(EXAMPLE);
        let counts: Vec<usize> = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
            .iter()
            .map(|&(r, d)| trees(&grid, r, d))
            .collect();
        assert_eq!(counts.iter().product::<usize>(), 336);
    }
}