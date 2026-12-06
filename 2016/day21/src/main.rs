//! AoC 2016 Day 21: Scrambled Letters and Hash.
//!
//! The system stores passwords behind a series of six operation kinds applied
//! to a short letter string: swapping letters at two positions, swapping two
//! letters everywhere they occur, rotating the whole string left or right,
//! rotating right by a count driven by a letter's index, reversing an
//! inclusive position span, and moving a single letter from one position to
//! another. Part One applies the puzzle's 100 operations to `abcdefgh`; Part
//! Two recovers the original password that produces a given final hash by
//! walking the same operations backwards with each one inverted.

use std::env;
use std::fs;
use std::path::PathBuf;

/// One scrambling instruction, parsed verbatim from its input line.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    /// Exchange the letters currently sitting at indexes `0` and `1`.
    SwapPos(usize, usize),
    /// Exchange every occurrence of the two letters, wherever they appear.
    SwapLetter(char, char),
    /// Shift the whole string left by `n` steps: `abcd` -> `bcda`.
    RotateLeft(u32),
    /// Shift the whole string right by `n` steps: `abcd` -> `dabc`.
    RotateRight(u32),
    /// Right-rotate based on letter `c`: rotate 1 + index times, where index
    /// is found before any rotation happens, plus one extra time when the
    /// index is at least 4.
    RotateBy(char),
    /// Reverse the letters in the inclusive index span `[x..=y]`.
    Reverse(usize, usize),
    /// Cut the letter at index `x`, then paste it so it lands at index `y`.
    Move(usize, usize),
}

fn token_num(tok: &str, line: &str) -> usize {
    tok.parse::<usize>()
        .unwrap_or_else(|_| panic!("expected a position in {line:?}"))
}

/// Parse one instruction line into its `Op`.
fn parse_op(line: &str) -> Op {
    let t: Vec<&str> = line.trim().split_whitespace().collect();
    match t[0] {
        "swap" => {
            assert_eq!(t[1], t[4], "mixing swap kinds in {line:?}");
            match t[1] {
                "position" => Op::SwapPos(token_num(t[2], line), token_num(t[5], line)),
                "letter" => Op::SwapLetter(
                    t[2].chars().next().expect("empty letter"),
                    t[5].chars().next().expect("empty letter"),
                ),
                other => panic!("unknown swap target kind {other:?} in {line:?}"),
            }
        }
        "rotate" => match t[1] {
            "left" => Op::RotateLeft(token_num(t[2], line) as u32),
            "right" => Op::RotateRight(token_num(t[2], line) as u32),
            "based" => Op::RotateBy(t[6].chars().next().expect("empty letter")),
            other => panic!("unknown rotate variant {other:?} in {line:?}"),
        },
        "reverse" => Op::Reverse(token_num(t[2], line), token_num(t[4], line)),
        "move" => Op::Move(token_num(t[2], line), token_num(t[5], line)),
        other => panic!("unknown op verb {other:?} in {line:?}"),
    }
}

fn parse_ops(input: &str) -> Vec<Op> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_op)
        .collect()
}

/// Apply one operation to the string in place.
fn apply(s: &mut Vec<char>, op: &Op) {
    match op {
        Op::SwapPos(x, y) => s.swap(*x, *y),
        Op::SwapLetter(a, b) => {
            for c in s.iter_mut() {
                if *c == *a {
                    *c = *b;
                } else if *c == *b {
                    *c = *a;
                }
            }
        }
        Op::RotateLeft(n) => {
            let k = (*n as usize) % s.len();
            s.rotate_left(k);
        }
        Op::RotateRight(n) => {
            let k = (*n as usize) % s.len();
            s.rotate_right(k);
        }
        Op::RotateBy(c) => {
            let pos = s.iter().position(|&k| k == *c);
            let i = match pos {
                Some(i) => i,
                None => panic!("rotate-by letter {c} not in string"),
            };
            let r = 1 + i + (i >= 4) as usize;
            let k = r % s.len();
            s.rotate_right(k);
        }
        Op::Reverse(x, y) => s[*x..=*y].reverse(),
        Op::Move(x, y) => {
            let ch = s.remove(*x);
            s.insert(*y, ch);
        }
    }
}

/// Apply the inverse of `op` to `s`, exactly cancelling one forward pass.
fn undo(s: &mut Vec<char>, op: &Op) {
    match op {
        Op::SwapPos(_, _) | Op::SwapLetter(_, _) | Op::Reverse(_, _) => apply(s, op),
        Op::RotateLeft(n) => {
            let k = (*n as usize) % s.len();
            s.rotate_right(k);
        }
        Op::RotateRight(n) => {
            let k = (*n as usize) % s.len();
            s.rotate_left(k);
        }
        Op::RotateBy(_) => {
            let Op::RotateBy(c) = op else { unreachable!() };
            let l = s.len();
            let j = s.iter().position(|&k| k == *c).expect("letter missing in rotate-by undo");
            // Forward maps a pre-rotation index i to post-rotation index
            // (i + 1 + i + (i >= 4)) mod l, so walk the candidates until one
            // explains where `c` ended up, then rotate back by that amount.
            let mut hit = None;
            for i in 0..l {
                let r = 1 + i + (i >= 4) as usize;
                if (i + r) % l == j {
                    hit = Some((i, r));
                    break;
                }
            }
            let (i, r) = hit.expect("no pre-rotation index explains rotate-by target");
            s.rotate_left(r % l);
            assert_eq!(s[i], *c, "rotate-by undo left the letter off-index");
        }
        Op::Move(x, y) => {
            let ch = s.remove(*y);
            s.insert(*x, ch);
        }
    }
}

/// Run the whole instruction list over `start`, in order.
fn scramble(start: &str, ops: &[Op]) -> String {
    let mut s: Vec<char> = start.chars().collect();
    for op in ops {
        apply(&mut s, op);
    }
    s.iter().collect()
}

/// Recover the input string whose scramble lands exactly on `target`, by
/// inverting every operation in reverse order.
fn unscramble(target: &str, ops: &[Op]) -> String {
    let mut s: Vec<char> = target.chars().collect();
    for op in ops.iter().rev() {
        undo(&mut s, op);
    }
    s.iter().collect()
}

fn main() {
    let input = load_input();
    let ops = parse_ops(&input);
    let part_a = scramble("abcdefgh", &ops);
    let part_b = unscramble(PART_TWO_TARGET, &ops);
    println!("Part A (scrambled abcdefgh) : {part_a}");
    println!("Part B (unscrambled {PART_TWO_TARGET}) : {part_b}");
    assert_eq!(scramble(&part_b, &ops), PART_TWO_TARGET, "Part B must re-scramble to its target");
}

/// The scrambled password the live statement asks to recover in Part Two.
const PART_TWO_TARGET: &str = "fbgdceah";

fn load_input() -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = std::env::current_dir() {
        candidates.push(dir.join("input.txt"));
    }
    if let Ok(dir) = env::var("CARGO_MANIFEST_DIR") {
        candidates.push(PathBuf::from(dir).join("input.txt"));
    }
    for path in candidates {
        if path.exists() {
            return fs::read_to_string(&path).expect("failed to read input.txt");
        }
    }
    eprintln!("could not find input.txt");
    std::process::exit(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's worked example, step for step, starting from `abcde`.
    const STATEMENT_EXAMPLE: &str = "\
swap position 4 with position 0
swap letter d with letter b
reverse positions 0 through 4
rotate left 1 step
move position 1 to position 4
move position 3 to position 0
rotate based on position of letter b
rotate based on position of letter d";

    fn steps_upto(n: usize) -> String {
        let ops: Vec<Op> = STATEMENT_EXAMPLE.lines().take(n).map(parse_op).collect();
        scramble("abcde", &ops)
    }

    #[test]
    fn example_swap_positions() {
        assert_eq!(steps_upto(1), "ebcda");
    }

    #[test]
    fn example_swap_letters() {
        assert_eq!(steps_upto(2), "edcba");
    }

    #[test]
    fn example_reverse_span() {
        assert_eq!(steps_upto(3), "abcde");
    }

    #[test]
    fn example_rotate_left_one() {
        assert_eq!(steps_upto(4), "bcdea");
    }

    #[test]
    fn example_move_down() {
        assert_eq!(steps_upto(5), "bdeac");
    }

    #[test]
    fn example_move_up() {
        assert_eq!(steps_upto(6), "abdec");
    }

    #[test]
    fn example_rotate_by_small_index() {
        // b sits at index 1 (< 4): 1 + 1 = 2 right rotations.
        assert_eq!(steps_upto(7), "ecabd");
    }

    #[test]
    fn example_rotate_by_large_index_final() {
        // d sits at index 4 (>= 4): 1 + 4 + 1 = 6 right rotations.
        assert_eq!(steps_upto(8), "decab");
    }

    #[test]
    fn statement_rotate_directions() {
        // Direct quotes: one right rotation turns `abcd` into `dabc`; a left
        // shift sends the first letter wrapping to the end.
        let mut s = vec!['a', 'b', 'c', 'd'];
        apply(&mut s, &Op::RotateRight(1));
        assert_eq!(s, vec!['d', 'a', 'b', 'c']);
        let mut s = vec!['a', 'b', 'c', 'd'];
        apply(&mut s, &Op::RotateLeft(1));
        assert_eq!(s, vec!['b', 'c', 'd', 'a']);
    }

    /// One instruction of each of the six kinds, exercising the big-index
    /// branch of rotate-by (letter at index >= 4) and moves in both
    /// directions.
    const INVERSE_CASE: &str = "\
swap position 1 with position 4
swap letter c with letter f
rotate left 3 steps
rotate right 5 steps
rotate based on position of letter h
reverse positions 2 through 6
move position 0 to position 5
move position 5 to position 1";

    #[test]
    fn undo_restores_state_for_each_op_kind() {
        let start = vec!['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];
        for line in INVERSE_CASE.lines() {
            let op = parse_op(line);
            let mut s = start.clone();
            apply(&mut s, &op);
            let mid = s.clone();
            undo(&mut s, &op);
            assert_eq!(s, start, "undo({line:?}) did not restore the start state");
            // Idempotence of the pair: re-applying from the midpoint gives
            // back what a single apply produced, confirming the inverse is
            // aligned with this exact op instance.
            let mut s2 = mid.clone();
            undo(&mut s2, &op);
            assert_eq!(s2, start, "undo({line:?}) mismatched its own midpoint");
        }
    }

    #[test]
    fn unscramble_round_trips_a_full_program() {
        let ops: Vec<Op> = INVERSE_CASE.lines().map(parse_op).collect();
        let scrambled = scramble("abcdefgh", &ops);
        assert_eq!(unscramble(&scrambled, &ops), "abcdefgh");
    }
}