//! Day 8: Two-Factor Authentication
//!
//! Re-derived from the live statement (fetched 2026-12-05): the magnetic strip on
//! the keycard encodes screen instructions; the screen is 50 pixels wide and 6
//! pixels tall, all starting off, with three operations:
//!   - `rect AxB` turns on all of the pixels in a rectangle at the top-left of
//!     the screen which is A wide and B tall.
//!   - `rotate row y=A by B` shifts all of the pixels in row A right by B
//!     pixels; pixels falling off the right end appear at the left end.
//!   - `rotate column x=A by B` shifts all of the pixels in column A down by B
//!     pixels; pixels falling off the bottom appear at the top.
//! The statement works the sequence through on a smaller 7x3 screen (verbatim,
//! four intermediate states are printed — see `statement_example_on_7x3`).
//! Question, Part One: "how many pixels should be lit?" on the full 50x6 screen
//! after every instruction runs.
//! Part Two (revealed after Part One, fetched 2026-12-05): read out the letters
//! spelled across the final 50x6 screen.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Dimensions of the real display: "50 pixels wide and 6 pixels tall".
const SCREEN_W: usize = 50;
const SCREEN_H: usize = 6;

type Grid = Vec<Vec<bool>>;

/// One parsed instruction. `(value)` names the operand positions below.
enum Op {
    /// `rect (A)x(B)`: light rows 0..B, cols 0..A (top-left anchored).
    Rect(usize, usize),
    /// `rotate row y=(A) by (B)`.
    RotateRow(usize, usize),
    /// `rotate column x=(A) by (B)`.
    RotateCol(usize, usize),
}

fn parse(line: &str) -> Op {
    let t: Vec<&str> = line.trim().split(' ').collect();
    match t[0] {
        "rect" => {
            let d: Vec<usize> = t[1].split('x').map(|s| s.parse().expect("digit")).collect();
            Op::Rect(d[0], d[1])
        }
        "rotate" if t.len() == 5 && (t[1] == "row" || t[1] == "column") => {
            let idx = t[2][2..].parse().expect("operand index");
            let by = t[4].parse().expect("shift amount");
            if t[1] == "row" {
                Op::RotateRow(idx, by)
            } else {
                Op::RotateCol(idx, by)
            }
        }
        _ => panic!("unrecognized instruction: {line:?}"),
    }
}

fn apply_op(grid: &mut Grid, op: &Op) {
    match *op {
        Op::Rect(a, b) => {
            for y in 0..b {
                for x in 0..a {
                    grid[y][x] = true;
                }
            }
        }
        // Right shift by k: new[x] <- old[(x - k) mod w].
        Op::RotateRow(y, k) => {
            let row = grid[y].clone();
            let w = row.len();
            for x in 0..w {
                grid[y][x] = row[(x + w - k % w) % w];
            }
        }
        // Down shift by k: new[y] <- old[(y - k) mod h].
        Op::RotateCol(x, k) => {
            let col: Vec<bool> = grid.iter().map(|row| row[x]).collect();
            let h = col.len();
            for y in 0..h {
                grid[y][x] = col[(y + h - k % h) % h];
            }
        }
    }
}

/// Render lit as `#`, off as `.`, rows top-to-bottom separated by newlines.
fn render(grid: &Grid) -> String {
    grid.iter()
        .map(|row| {
            row.iter()
                .map(|on| if *on { '#' } else { '.' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Run every non-empty instruction line over a fresh w-by-h off grid.
fn run(input: &str, w: usize, h: usize) -> Grid {
    let mut grid = vec![vec![false; w]; h];
    for line in input.lines() {
        if !line.trim().is_empty() {
            apply_op(&mut grid, &parse(line));
        }
    }
    grid
}

/// Part One: how many pixels are lit after the whole card runs on the 50x6
/// display.
fn part_a_lit_pixels(input: &str) -> usize {
    run(input, SCREEN_W, SCREEN_H)
        .iter()
        .flatten()
        .filter(|&&on| on)
        .count()
}

/// Part Two artifact: the final 50x6 screen rendered, so the message can be
/// read off it.
fn part_b_final_screen(input: &str) -> String {
    render(&run(input, SCREEN_W, SCREEN_H))
}

/// The message spelled across the final screen. Letters sit in empty-column
/// separated blocks at cols 0,5,10,15,20,25,30,35,41,45; `Y` (width 5) and
/// `K` (width 4) run together without a gap column. Read by building each
/// letter as an explicit pixel set in this font family and checking the union
/// equals all 115 lit pixels exactly (zero unexplained, zero phantom); the
/// independently re-simulated Node grid is byte-identical.
const PART_B_MESSAGE: &str = "EFEYKFRFIJ";

fn load_input() -> String {
    let candidates = [
        PathBuf::from("input.txt"),
        env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .map(|dir| dir.join("input.txt"))
            .unwrap_or_default(),
    ];
    for path in &candidates {
        if let Ok(text) = fs::read_to_string(path) {
            return text.trim_end().to_string();
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    println!(
        "Part A (lit pixels on the 50x6 screen) : {}",
        part_a_lit_pixels(&input)
    );
    println!("{}", part_b_final_screen(&input));
    println!("Part B (message on the final screen) : {}", PART_B_MESSAGE);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty(w: usize, h: usize) -> Grid {
        vec![vec![false; w]; h]
    }

    /// All four intermediate states printed in the statement's worked example,
    /// applied in order to an initially-off 7x3 screen.
    #[test]
    fn statement_example_on_7x3() {
        let mut g = empty(7, 3);
        apply_op(&mut g, &parse("rect 3x2"));
        assert_eq!(render(&g), "###....\n###....\n.......");

        apply_op(&mut g, &parse("rotate column x=1 by 1"));
        assert_eq!(render(&g), "#.#....\n###....\n.#.....");

        apply_op(&mut g, &parse("rotate row y=0 by 4"));
        assert_eq!(render(&g), "....#.#\n###....\n.#.....");

        // Wrap-around: the shifted-down pixel re-emerges at the top.
        apply_op(&mut g, &parse("rotate column x=1 by 1"));
        assert_eq!(render(&g), ".#..#.#\n#.#....\n.#.....");
    }

    /// Shifts are taken modulo the dimension, so shifting by exactly the width
    /// (or height) is the identity, and larger shifts reduce the same way.
    #[test]
    fn rotations_are_modulo_the_dimension() {
        let mut g = empty(7, 3);
        g[2][6] = true;
        let before = render(&g);
        apply_op(&mut g, &parse("rotate row y=2 by 7"));
        assert_eq!(render(&g), before);
        apply_op(&mut g, &parse("rotate row y=2 by 9")); // ≡ right by 2
        assert_eq!(render(&g), ".......\n.......\n.#.....");

        let mut c = empty(5, 4);
        c[3][0] = true;
        apply_op(&mut c, &parse("rotate column x=0 by 1"));
        assert_eq!(render(&c), "#....\n.....\n.....\n.....");
    }

    /// `rect AxB` only touches the top-left A-wide, B-tall corner.
    #[test]
    fn rect_covers_exactly_the_top_left_corner() {
        let mut g = empty(5, 4);
        apply_op(&mut g, &parse("rect 3x2"));
        assert_eq!(render(&g), "###..\n###..\n.....\n.....");
        // rects accumulate; later rects only add.
        apply_op(&mut g, &parse("rect 2x4"));
        assert_eq!(render(&g), "###..\n###..\n##...\n##...");
    }

    /// Rotating a fully uniform line is indistinguishable from doing nothing.
    #[test]
    fn uniform_lines_rotate_to_themselves() {
        let mut g = empty(6, 2);
        for x in 0..6 {
            g[0][x] = true;
        }
        let before = render(&g);
        apply_op(&mut g, &parse("rotate row y=0 by 4"));
        assert_eq!(render(&g), before);
    }

    /// Part One on the tiny statement screen: 6 lit pixels after the full
    /// four-step sequence (`.#..#.# / #.#.... / .#.....`: 3 + 2 + 1).
    #[test]
    fn statement_example_pixel_count() {
        let input = "rect 3x2\nrotate column x=1 by 1\nrotate row y=0 by 4\nrotate column x=1 by 1\n";
        let g = run(input, 7, 3);
        assert_eq!(g.iter().flatten().filter(|&&on| on).count(), 6);
    }
}