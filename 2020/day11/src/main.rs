use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Floor,
    Empty,
    Occupied,
}

fn parse(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.trim()
                .chars()
                .map(|c| match c {
                    '.' => Cell::Floor,
                    'L' => Cell::Empty,
                    '#' => Cell::Occupied,
                    other => panic!("unexpected char {other}"),
                })
                .collect()
        })
        .collect()
}

fn count_occupied(grid: &[Vec<Cell>]) -> usize {
    grid.iter().flatten().filter(|&&c| c == Cell::Occupied).count()
}

/// One simultaneous round. `visible` = look along rays instead of adjacent cells.
/// `threshold` = occupied count that empties a seat (4 adjacent / 5 visible).
fn step(grid: &[Vec<Cell>], visible: bool, threshold: usize) -> Vec<Vec<Cell>> {
    let h = grid.len();
    let w = grid[0].len();
    let dirs: [(isize, isize); 8] = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1), (0, 1),
        (1, -1), (1, 0), (1, 1),
    ];
    let mut next = grid.to_vec();
    for y in 0..h {
        for x in 0..w {
            if grid[y][x] == Cell::Floor {
                continue;
            }
            let mut occupied = 0;
            for &(dy, dx) in &dirs {
                if visible {
                    let (mut ny, mut nx) = (y as isize + dy, x as isize + dx);
                    while ny >= 0 && ny < h as isize && nx >= 0 && nx < w as isize {
                        match grid[ny as usize][nx as usize] {
                            Cell::Occupied => {
                                occupied += 1;
                                break;
                            }
                            Cell::Empty => break,
                            Cell::Floor => {}
                        }
                        ny += dy;
                        nx += dx;
                    }
                } else if ny_ok(grid, y, x, dy, dx) && grid[(y as isize + dy) as usize][(x as isize + dx) as usize] == Cell::Occupied
                {
                    occupied += 1;
                }
            }
            if grid[y][x] == Cell::Empty && occupied == 0 {
                next[y][x] = Cell::Occupied;
            } else if grid[y][x] == Cell::Occupied && occupied >= threshold {
                next[y][x] = Cell::Empty;
            }
        }
    }
    next
}

fn ny_ok(grid: &[Vec<Cell>], y: usize, x: usize, dy: isize, dx: isize) -> bool {
    let ny = y as isize + dy;
    let nx = x as isize + dx;
    ny >= 0 && nx >= 0 && (ny as usize) < grid.len() && (nx as usize) < grid[0].len()
}

/// Iterate until stable; return final occupied count.
fn simulate(input_grid: &[Vec<Cell>], visible: bool, threshold: usize) -> usize {
    let mut grid = input_grid.to_vec();
    loop {
        let next = step(&grid, visible, threshold);
        if next == grid {
            return count_occupied(&grid);
        }
        grid = next;
    }
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let grid = parse(&input);
    println!("Part A (occupied, adjacent rule) : {}", simulate(&grid, false, 4));
    println!("Part B (occupied, visible rule) : {}", simulate(&grid, true, 5));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
L.LL.LL.LL
LLLLLLL.LL
L.L.L..L..
LLLL.LL.LL
L.LL.LL.LL
L.LLLLL.LL
..L.L.....
LLLLLLLLLL
L.LLLLLL.L
L.LLLLL.LL
";

    #[test]
    fn part_a_example() {
        assert_eq!(simulate(&parse(EXAMPLE), false, 4), 37);
    }

    #[test]
    fn part_b_example() {
        // Statement's part two: visible rule with threshold 5 ends at 26.
        assert_eq!(simulate(&parse(EXAMPLE), true, 5), 26);
    }
}