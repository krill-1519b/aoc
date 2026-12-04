//! Day 2: Bathroom Security
//!
//! Re-derived from the live statement: each line of U/D/L/R instructions
//! corresponds to one button — start on the previous button ("5" for the
//! first line), move to adjacent buttons on the keypad; "if a move doesn't
//! lead to a button, ignore it"; press whatever button you're on at the end
//! of each line.
//!
//! Part One keypad:
//!
//! ```text
//! 1 2 3
//! 4 5 6
//! 7 8 9
//! ```
//!
//! Worked example printed in the statement: `ULL` lands on "1", `RRDDD`
//! ends on "9", `LURDL` ends on "8", `UUUUD` ends on "5" — so the bathroom
//! code is "1985".
//!
//! Part Two (live statement): the real keypad is not what was imagined —
//!
//! ```text
//!     1
//!   2 3 4
//! 5 6 7 8 9
//!   A B C
//!     D
//! ```
//!
//! With the same example instructions, the lines end on 5, D, B, 3 — "the
//! code would be 5DB3".

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Walk a sequence of instruction lines over a keypad given as
/// label -> (x right, y down) positions. Returns the labels pressed in
/// order. Moves off the keypad are ignored; each line starts where the
/// previous one ended (the first line starts at `start`).
fn walk_keypad<'a>(
    input: &str,
    keypad: &'a HashMap<char, (i64, i64)>,
    start: char,
) -> Result<Vec<&'a char>, String> {
    let mut by_pos = HashMap::new();
    for (label, pos) in keypad {
        by_pos.insert(*pos, label);
    }
    let mut pos = *keypad
        .get(&start)
        .ok_or_else(|| format!("start button {start:?} is not on the keypad"))?;
    let mut pressed = Vec::with_capacity(input.lines().count());
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        for step in line.chars() {
            let (dx, dy) = match step {
                'U' => (0, -1),
                'D' => (0, 1),
                'L' => (-1, 0),
                'R' => (1, 0),
                other => return Err(format!("invalid move {:?} in line {:?}", other, line)),
            };
            let next = (pos.0 + dx, pos.1 + dy);
            if by_pos.contains_key(&next) {
                pos = next; // moves off the keypad are ignored
            }
        }
        let label = *by_pos
            .get(&pos)
            .ok_or_else(|| "walk left the keypad (should be impossible)".to_string())?;
        pressed.push(label);
    }
    Ok(pressed)
}

fn square_keypad() -> HashMap<char, (i64, i64)> {
    (b'1'..=b'9')
        .map(|digit| ((digit as char), (((digit - b'1') % 3) as i64, ((digit - b'1') / 3) as i64)))
        .collect()
}

/// The real bathroom keypad from Part Two:
///
/// ```text
///     1
///   2 3 4
/// 5 6 7 8 9
///   A B C
///     D
/// ```
fn diamond_keypad() -> HashMap<char, (i64, i64)> {
    [
        ('1', (2, 0)), ('2', (1, 1)), ('3', (2, 1)), ('4', (3, 1)),
        ('5', (0, 2)), ('6', (1, 2)), ('7', (2, 2)), ('8', (3, 2)), ('9', (4, 2)),
        ('A', (1, 3)), ('B', (2, 3)), ('C', (3, 3)),
        ('D', (2, 4)),
    ]
    .into_iter()
    .collect()
}

/// The bathroom code under the 3x3 numeric keypad, starting at "5".
fn bathroom_code(input: &str) -> Result<String, String> {
    let keypad = square_keypad();
    Ok(walk_keypad(input, &keypad, '5')?
        .iter()
        .copied()
        .collect())
}

/// The bathroom code under the real diamond-shaped keypad, starting at "5".
fn diamond_bathroom_code(input: &str) -> Result<String, String> {
    let keypad = diamond_keypad();
    Ok(walk_keypad(input, &keypad, '5')?
        .iter()
        .copied()
        .collect())
}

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
            return text;
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    let part_a = bathroom_code(&input);
    let part_b = diamond_bathroom_code(&input);
    let (part_a, part_b) = match (part_a, part_b) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(err), _) | (_, Err(err)) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    println!("Part A (bathroom code on the 3x3 keypad) : {part_a}");
    println!("Part B (bathroom code on the real diamond keypad) : {part_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement worked example, line by line: "You start at \"5\" and move
    /// up (to \"2\"), left (to \"1\"), and left (you can't, and stay on
    /// \"1\"), so the first button is 1."
    #[test]
    fn ull_lands_on_1() {
        assert_eq!(walk_example_line("ULL", '5'), '1');
    }

    /// "...move right twice (to \"3\") and then down three times (stopping
    /// at \"9\" after two moves and ignoring the third), ending up with 9."
    #[test]
    fn rrddd_lands_on_9() {
        assert_eq!(walk_example_line("RRDDD", '1'), '9');
    }

    /// "Continuing from \"9\", you move left, up, right, down, and left,
    /// ending with 8."
    #[test]
    fn lurdll_lands_on_8() {
        assert_eq!(walk_example_line("LURDL", '9'), '8');
    }

    /// "Finally, you move up four times (stopping at \"2\"), then down once,
    /// ending with 5."
    #[test]
    fn uuuud_lands_on_5() {
        assert_eq!(walk_example_line("UUUUD", '8'), '5');
    }

    fn walk_example_line(line: &str, start: char) -> char {
        let keypad = square_keypad();
        let pressed = walk_keypad(line, &keypad, start).unwrap();
        assert_eq!(pressed.len(), 1);
        *pressed[0]
    }

    /// Full statement example: "in this example, the bathroom code is 1985."
    #[test]
    fn full_example_is_1985() {
        let code = bathroom_code("ULL\nRRDDD\nLURDL\nUUUUD").unwrap();
        assert_eq!(code, "1985");
    }

    /// A trailing blank line (final newline) adds no extra press.
    #[test]
    fn trailing_newline_is_ignored() {
        let keypad = square_keypad();
        let pressed = walk_keypad("ULL\nRRDDD\nLURDL\nUUUUD\n", &keypad, '5').unwrap();
        assert_eq!(pressed.iter().copied().collect::<String>(), "1985");
    }

    /// Invalid steps are skipped mid-line while valid ones still apply.
    #[test]
    fn invalid_moves_are_ignored() {
        let keypad = square_keypad();
        // From '5': L->'4'; U->'1'; D->'4'.
        let pressed = walk_keypad("LUD", &keypad, '5').unwrap();
        assert_eq!(pressed.iter().copied().collect::<String>(), "4");
    }

    /// Part Two example line 1: "You start at \"5\" and don't move at all
    /// (up and left are both edges), ending at 5."
    #[test]
    fn diamond_ull_stays_on_5() {
        let keypad = diamond_keypad();
        let pressed = walk_keypad("ULL", &keypad, '5').unwrap();
        assert_eq!(pressed.iter().copied().collect::<String>(), "5");
    }

    /// Part Two example line 2: "you move right twice and down three times
    /// (through \"6\", \"7\", \"B\", \"D\", \"D\"), ending at D."
    #[test]
    fn diamond_rrddd_ends_at_d() {
        let keypad = diamond_keypad();
        let pressed = walk_keypad("RRDDD", &keypad, '5').unwrap();
        assert_eq!(pressed.iter().copied().collect::<String>(), "D");
    }

    /// Part Two example line 3: "from \"D\", you move five more times
    /// (through \"D\", \"B\", \"C\", \"C\", \"B\"), ending at B." (the Ls
    /// hit edges at x=1 and fail; U/R/L walk D->B->C->B)
    #[test]
    fn diamond_lurdll_ends_at_b() {
        let keypad = diamond_keypad();
        let pressed = walk_keypad("LURDL", &keypad, 'D').unwrap();
        assert_eq!(pressed.iter().copied().collect::<String>(), "B");
    }

    /// Part Two example line 4: "after five more moves, you end at 3."
    /// (from B: up to 7, up to 3, up to 1, edge, down to 3)
    #[test]
    fn diamond_uuuud_ends_at_3() {
        let keypad = diamond_keypad();
        let pressed = walk_keypad("UUUUD", &keypad, 'B').unwrap();
        assert_eq!(pressed.iter().copied().collect::<String>(), "3");
    }

    /// Full Part Two statement example: "given the actual keypad layout,
    /// the code would be 5DB3."
    #[test]
    fn diamond_full_example_is_5db3() {
        let code = diamond_bathroom_code("ULL\nRRDDD\nLURDL\nUUUUD").unwrap();
        assert_eq!(code, "5DB3");
    }
}