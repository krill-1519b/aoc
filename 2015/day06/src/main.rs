//! AoC 2015 Day 6 — "Probably a Fire Hazard"
//!
//! Part A: 1000x1000 grid of lights (coords 0..999), starting all off.
//! Follow instructions in order, each an inclusive rectangle given by two
//! opposite corners:
//!   - `turn on`  sets every light in the range to on,
//!   - `turn off` sets every light in the range to off,
//!   - `toggle`   flips every light in the range.
//! Answer: how many lights are lit after all instructions.
//!
//! Part B: same instructions but with individual brightness levels (start
//! at zero):
//!   - `turn on`  increases brightness by 1,
//!   - `turn off` decreases brightness by 1, minimum zero,
//!   - `toggle`   increases brightness by 2.
//! Answer: total brightness of all lights combined.

const GRID: usize = 1000;

enum Action {
    On,
    Off,
    Toggle,
}

struct Instruction {
    action: Action,
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
}

/// Parse one instruction line like `toggle 322,558 through 977,958`.
fn parse_instruction(line: &str) -> Instruction {
    let (action, coords) = match line.split_once(' ') {
        Some(("turn", rest)) => {
            let (verb, coords) = rest
                .split_once(' ')
                .expect("malformed turn instruction");
            match verb {
                "on" => (Action::On, coords),
                "off" => (Action::Off, coords),
                other => panic!("unknown verb: {other}"),
            }
        }
        Some(("toggle", coords)) => (Action::Toggle, coords),
        _ => panic!("unrecognized instruction: {line:?}"),
    };
    // coords look like `X,Y through X,Y` with possibly unordered corners.
    let (a, b) = rest_coords(coords);
    Instruction {
        action,
        x1: a.0.min(b.0),
        y1: a.1.min(b.1),
        x2: a.0.max(b.0),
        y2: a.1.max(b.1),
    }
}

fn rest_coords(coords: &str) -> ((usize, usize), (usize, usize)) {
    let (left, right) = coords
        .split_once(" through ")
        .expect("missing 'through' in coordinates");
    (parse_coord(left), parse_coord(right))
}

fn parse_coord(s: &str) -> (usize, usize) {
    let (x, y) = s
        .split_once(',')
        .expect("coordinate pair needs a comma");
    (x.parse().unwrap(), y.parse().unwrap())
}

/// Apply all parsed instructions to a fresh grid and return the count of
/// lights that end up on.
fn lit_after_instructions(instructions: &[Instruction]) -> usize {
    let mut grid = vec![false; GRID * GRID];
    for ins in instructions {
        for y in ins.y1..=ins.y2 {
            for x in ins.x1..=ins.x2 {
                let i = y * GRID + x;
                match ins.action {
                    Action::On => grid[i] = true,
                    Action::Off => grid[i] = false,
                    Action::Toggle => grid[i] = !grid[i],
                }
            }
        }
    }
    grid.iter().filter(|&&lit| lit).count()
}

/// Number of lights left on after running the raw instruction text.
pub fn part_a(input: &str) -> usize {
    let instructions = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(parse_instruction)
        .collect::<Vec<_>>();
    lit_after_instructions(&instructions)
}

/// Total brightness after interpreting the same instructions with the
/// mistranslated meanings: `turn on` adds 1, `turn off` subtracts 1 down to
/// zero, `toggle` adds 2, all starting at zero.
pub fn total_brightness(input: &str) -> usize {
    let mut grid = vec![0u32; GRID * GRID];
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let ins = parse_instruction(line);
        for y in ins.y1..=ins.y2 {
            for x in ins.x1..=ins.x2 {
                let i = y * GRID + x;
                match ins.action {
                    Action::On => grid[i] += 1,
                    Action::Off => grid[i] = grid[i].saturating_sub(1),
                    Action::Toggle => grid[i] += 2,
                }
            }
        }
    }
    grid.iter().map(|&v| v as usize).sum()
}

fn read_input() -> String {
    std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir")
}

fn main() {
    let input = read_input();
    println!("Part A (lights lit): {}", part_a(&input));
    println!("Part B (total brightness): {}", total_brightness(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples_part_a() {
        // From the live puzzle statement (fetched 2026-11-30):
        // `turn on 0,0 through 999,999` turns on (or leaves on) every light.
        assert_eq!(part_a("turn on 0,0 through 999,999\n"), 1_000_000);
        // `toggle 0,0 through 999,0` toggles the first line of 1000 lights,
        // turning off the ones that were on → 1,000,000 - 1,000 remain lit.
        assert_eq!(
            part_a("turn on 0,0 through 999,999\ntoggle 0,0 through 999,0\n"),
            999_000
        );
        // `turn off 499,499 through 500,500` turns off (or leave off) the
        // middle four lights → 1,000,000 - 4 remain lit.
        assert_eq!(
            part_a("turn on 0,0 through 999,999\nturn off 499,499 through 500,500\n"),
            999_996
        );
        // Toggling a single light from the all-off start turns it on.
        assert_eq!(part_a("toggle 5,7 through 5,7\n"), 1);
    }

    #[test]
    fn statement_examples_part_b() {
        // From the live Part Two statement (fetched 2026-11-30):
        // `turn on 0,0 through 0,0` increases the total brightness by 1.
        assert_eq!(total_brightness("turn on 0,0 through 0,0\n"), 1);
        // `toggle 0,0 through 999,999` increases the total brightness by
        // 2000000 (one million lights x +2).
        assert_eq!(total_brightness("toggle 0,0 through 999,999\n"), 2_000_000);
        // Re-derived: turn on then turn off the whole grid ends at zero;
        // partial overlap is clamped, so turning a dimmed light off stays 0.
        assert_eq!(
            total_brightness("turn on 0,0 through 999,999\nturn off 0,0 through 999,999\n"),
            0
        );
    }
}