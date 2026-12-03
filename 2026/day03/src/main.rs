use std::env;
use std::fs;

/// Parse the forest map: each non-empty line is a row, `#` marks a tree.
fn forest(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().map(|c| c == '#').collect())
        .collect()
}

/// Number of grid-aligned squares whose four corner cells all hold trees.
fn count_grid_aligned(grid: &[Vec<bool>]) -> usize {
    let h = grid.len();
    if h == 0 {
        return 0;
    }
    let w = grid[0].len();
    let mut total = 0usize;
    for side in 1..h.min(w) {
        for top in 0..h - side {
            let bottom = top + side;
            for left in 0..w - side {
                let right = left + side;
                if grid[top][left]
                    && grid[top][right]
                    && grid[bottom][left]
                    && grid[bottom][right]
                {
                    total += 1;
                }
            }
        }
    }
    total
}

/// Number of squares at any rotation whose four vertices all hold trees.
///
/// Enumerates every pair of trees as a candidate diagonal. Given opposite
/// vertices P=(pr,pc), Q=(qr,qc), the other two vertices are
/// M +/- R90(Q-P)/2, which are integral iff pr+pc+qr+qc is even. Every
/// square is met once per diagonal, i.e. twice overall, so the running
/// total is halved at the end.
fn count_any_rotation(grid: &[Vec<bool>]) -> usize {
    let h = grid.len();
    if h == 0 {
        return 0;
    }
    let w = grid[0].len();
    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &t)| t)
                .map(move |(c, _)| (r as i64, c as i64))
        })
        .collect();
    let mut twice = 0usize;
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let (pr, pc) = trees[i];
            let (qr, qc) = trees[j];
            if (pr + pc + qr + qc) % 2 != 0 {
                continue;
            }
            let v1 = ((pr + qr + qc - pc) / 2, (pc + qc - qr + pr) / 2);
            let v2 = ((pr + qr - qc + pc) / 2, (pc + qc + qr - pr) / 2);
            if is_tree(grid, h, w, v1) && is_tree(grid, h, w, v2) {
                twice += 1;
            }
        }
    }
    assert!(twice % 2 == 0, "every square is counted once per diagonal");
    twice / 2
}

fn is_tree(grid: &[Vec<bool>], h: usize, w: usize, (r, c): (i64, i64)) -> bool {
    (0..h as i64).contains(&r) && (0..w as i64).contains(&c) && grid[r as usize][c as usize]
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
    let grid = forest(&input);
    println!(
        "Part A (grid-aligned squares with four tree corners): {}",
        count_grid_aligned(&grid)
    );
    println!(
        "Part B (squares at any rotation with four tree corners): {}",
        count_any_rotation(&grid)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_a_big_corner_frame_is_one() {
        assert_eq!(
            count_grid_aligned(&forest("#...#\n.....\n.....\n.....\n#...#\n")),
            1
        );
    }

    #[test]
    fn part_a_inset_columns_are_one() {
        assert_eq!(
            count_grid_aligned(&forest(".#..#\n.....\n.....\n.#..#\n.....\n")),
            1
        );
    }

    #[test]
    fn part_a_tiny_2x2_block_is_one() {
        assert_eq!(
            count_grid_aligned(&forest(".....\n.....\n.##..\n.##..\n.....\n")),
            1
        );
    }

    #[test]
    fn part_a_scattered_map_is_one() {
        assert_eq!(
            count_grid_aligned(&forest("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n")),
            1
        );
    }

    #[test]
    fn part_a_frame_plus_inner_block_is_two() {
        assert_eq!(count_grid_aligned(&forest("#..#\n.##.\n.##.\n#..#\n")), 2);
    }

    #[test]
    fn part_a_staircase_is_two() {
        assert_eq!(
            count_grid_aligned(&forest("#...#\n.....\n..#.#\n.....\n#.#.#\n")),
            2
        );
    }

    #[test]
    fn part_a_stacked_pairs_are_two() {
        assert_eq!(
            count_grid_aligned(&forest(
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"
            )),
            2
        );
    }

    #[test]
    fn part_a_jagged_strips_are_two() {
        assert_eq!(
            count_grid_aligned(&forest(".##..\n.##.#\n.....\n#.##.\n..##.\n")),
            2
        );
    }

    #[test]
    fn part_a_checker_rows_are_five() {
        assert_eq!(
            count_grid_aligned(&forest("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n")),
            5
        );
    }

    #[test]
    fn part_a_full_grid_is_thirty() {
        assert_eq!(
            count_grid_aligned(&forest("#####\n#####\n#####\n#####\n#####\n")),
            30
        );
    }

    #[test]
    fn part_b_axis_frame_still_one() {
        assert_eq!(
            count_any_rotation(&forest("#...#\n.....\n.....\n.....\n#...#\n")),
            1
        );
    }

    #[test]
    fn part_b_staggered_diamond_is_one() {
        assert_eq!(
            count_any_rotation(&forest(".#...\n....#\n.....\n#....\n...#.\n")),
            1
        );
    }

    #[test]
    fn part_b_plus_shape_is_one() {
        assert_eq!(
            count_any_rotation(&forest("..#..\n.....\n#...#\n.....\n..#..\n")),
            1
        );
    }

    #[test]
    fn part_b_stretched_diamond_is_one() {
        assert_eq!(
            count_any_rotation(&forest(
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#...."
            )),
            1
        );
    }

    #[test]
    fn part_b_sparse_rows_are_six() {
        assert_eq!(
            count_any_rotation(&forest(
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"
            )),
            6
        );
    }

    #[test]
    fn part_b_rings_are_six() {
        assert_eq!(
            count_any_rotation(&forest(
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."
            )),
            6
        );
    }

    #[test]
    fn part_b_dense_map_is_five() {
        assert_eq!(
            count_any_rotation(&forest("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n")),
            5
        );
    }

    #[test]
    fn part_b_full_seven_grid_is_196() {
        assert_eq!(
            count_any_rotation(&forest(
                "#######\n#######\n#######\n#######\n#######\n#######\n#######\n"
            )),
            196
        );
    }
}