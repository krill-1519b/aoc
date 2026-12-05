//! AoC 2016 Day 11: Radioisotope Thermoelectric Generators.
//!
//! Breadth-first search over elevator states (floors of every generator/chip
//! pair plus the elevator floor). A state is legal when no floor holds a bare
//! microchip next to a generator — including the floor the elevator is stopped
//! on, since nothing except connecting a pair shields a chip there. The
//! elevator stops on every floor it traverses (each stop is one step), so
//! moves run only between adjacent floors; the goal is every object on floor
//! four.

use std::collections::{HashSet, VecDeque};
use std::env;
use std::fs;

const MAX_ITEMS: usize = 8;
/// Bit layout inside a packed `u64` state:
///   entity i (0-based): bits 4i+1..4i     -> generator floor
///                        bits 4i+3..4i+2   -> microchip floor
///   bits 29..28         -> elevator floor
fn gen_shift(i: usize) -> u32 {
    4 * i as u32
}

fn chip_shift(i: usize) -> u32 {
    4 * i as u32 + 2
}

const ELEV_SHIFT: u32 = 28;

#[inline]
fn field(s: u64, shift: u32) -> u8 {
    ((s >> shift) & 3) as u8
}

#[inline]
fn set_field(s: u64, shift: u32, v: u8) -> u64 {
    (s & !((3u64) << shift)) | ((v as u64) << shift)
}

#[inline]
fn elev_of(s: u64) -> u8 {
    field(s, ELEV_SHIFT)
}

fn pack(elev: u8, floors_gen: &[u8; MAX_ITEMS], floors_chip: &[u8; MAX_ITEMS], n: usize) -> u64 {
    let mut s: u64 = 0;
    for i in 0..n {
        s |= (floors_gen[i] as u64) << gen_shift(i);
        s |= (floors_chip[i] as u64) << chip_shift(i);
    }
    s | ((elev as u64) << ELEV_SHIFT)
}

/// Floor ordinals appear once per input line; element names never contain them.
const ORDINALS: [&str; 4] = ["first", "second", "third", "fourth"];

/// Parse the facility layout into elements (in order of first appearance) and
/// the floor index of each item.
fn parse(text: &str) -> (Vec<String>, [u8; MAX_ITEMS], [u8; MAX_ITEMS]) {
    let mut elems: Vec<String> = Vec::new();
    let mut gens = [0u8; MAX_ITEMS];
    let mut chips = [0u8; MAX_ITEMS];
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_lowercase();
        let Some(floor) = ORDINALS
            .iter()
            .position(|w| lower.contains(w))
            .map(|f| f as u8)
        else {
            panic!("no floor ordinal in line: {line:?}")
        };
        if lower.contains("nothing relevant") {
            continue;
        }
        let body = line
            .split("contains ")
            .nth(1)
            .unwrap_or_else(|| panic!("bad line: {line:?}"));
        // Lists use ", and " before the last item and bare " and " for two-item
        // lists; element names contain neither separator.
        let body = body.replace(", and ", ", ").replace(" and ", ", ");
        for seg in body.split(',') {
            let seg = seg.trim().trim_start_matches("and ").trim();
            let seg = seg.trim_end_matches(['.', ' ', '\t']);
            if seg.is_empty() {
                continue;
            }
            let (name_head, is_gen) = if let Some(h) = seg.strip_suffix("generator") {
                (h, true)
            } else if let Some(h) = seg.strip_suffix("-compatible microchip") {
                (h, false)
            } else {
                panic!("unparsed segment: {seg:?}")
            };
            // name may carry a leading article ("a cobalt"); keep the last word
            let name = name_head
                .trim()
                .split_whitespace()
                .next_back()
                .unwrap_or_else(|| panic!("no element name in segment: {seg:?}"))
                .to_string();
            let idx = match elems.iter().position(|e| *e == name) {
                Some(i) => i,
                None => {
                    assert!(elems.len() < MAX_ITEMS, "too many element kinds");
                    elems.push(name.clone());
                    elems.len() - 1
                }
            };
            if is_gen {
                gens[idx] = floor;
            } else {
                chips[idx] = floor;
            }
        }
    }
    (elems, gens, chips)
}

/// Legal when no floor contains a generator while some unpaired chip sits there.
fn safe(s: u64, n: usize) -> bool {
    for f in 0..4u8 {
        let mut any_gen = false;
        let mut bare_chip = false;
        for i in 0..n {
            if field(s, gen_shift(i)) == f {
                any_gen = true;
            }
            if field(s, chip_shift(i)) == f && field(s, gen_shift(i)) != f {
                bare_chip = true;
            }
        }
        if any_gen && bare_chip {
            return false;
        }
    }
    true
}

fn goal_state(n: usize) -> u64 {
    let mut s: u64 = 0;
    for i in 0..n {
        s |= 3u64 << gen_shift(i);
        s |= 3u64 << chip_shift(i);
    }
    s | (3u64 << ELEV_SHIFT)
}

/// Minimum elevator steps to gather all objects on floor four, or None.
fn min_steps(start: u64, n: usize) -> Option<usize> {
    let goal = goal_state(n);
    if start == goal {
        return Some(0);
    }
    let mut visited: HashSet<u64> = HashSet::new();
    visited.insert(start);
    let mut queue: VecDeque<(u64, usize)> = VecDeque::new();
    queue.push_back((start, 0));
    while let Some((s, dist)) = queue.pop_front() {
        let e = elev_of(s);
        // Tokens (entity*2 + kind) currently sharing the elevator's floor.
        let mut here: Vec<u8> = Vec::with_capacity(2 * n);
        for i in 0..n {
            if field(s, gen_shift(i)) == e {
                here.push(2 * i as u8);
            }
            if field(s, chip_shift(i)) == e {
                here.push(2 * i as u8 + 1);
            }
        }
        let hlen = here.len();
        for ai in 0..hlen {
            let a = here[ai];
            for bi in ai..hlen {
                // Single item a, or the pair (a, b) when bi > ai.
                let shift_a = 4 * (a / 2) as u32 + 2 * (a % 2) as u32;
                let (shift_b, has_b) = if bi > ai {
                    let b = here[bi];
                    (4 * (b / 2) as u32 + 2 * (b % 2) as u32, true)
                } else {
                    (0, false)
                };
                // The elevator always stops on intermediate floors, so a move
                // covers exactly one floor up or down.
                for d in [e.wrapping_sub(1), e.wrapping_add(1)] {
                    if d > 3 || d == e {
                        continue;
                    }
                    let mut ns = set_field(s, shift_a, d);
                    if has_b {
                        ns = set_field(ns, shift_b, d);
                    }
                    ns = set_field(ns, ELEV_SHIFT, d);
                    if safe(ns, n) && visited.insert(ns) {
                        if ns == goal {
                            return Some(dist + 1);
                        }
                        queue.push_back((ns, dist + 1));
                    }
                }
            }
        }
    }
    None
}

fn load_input() -> String {
    let candidates = [
        env::current_dir().ok(),
        option_env!("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from),
    ]
    .into_iter()
    .flatten();
    for base in candidates {
        let path = base.join("input.txt");
        if let Ok(txt) = fs::read_to_string(&path) {
            return txt;
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn solve_case(part: &str, label: &str, text: &str) {
    let (elems, g, c) = parse(text);
    let n = elems.len();
    let start = pack(0, &g, &c, n);
    match min_steps(start, n) {
        Some(steps) => println!("Part {} ({label}) : {steps}", part),
        None => panic!("{part}: unsolvable"),
    }
}

fn main() {
    let raw = load_input();
    solve_case(
        "A",
        "minimum elevator steps to gather everything on the fourth floor",
        &raw,
    );

    // Part Two (confirmed by the live statement after Part One): four extra
    // unlisted items on the first floor — elerium and dilithium generator/microchip
    // pairs that also have to reach assembly.
    let full = format!(
        "The first floor contains an elerium generator and an elerium-compatible microchip.\n\
         The first floor contains a dilithium generator and a dilithium-compatible microchip.\n\
         {raw}"
    );
    solve_case(
        "B",
        "same, with added elerium and dilithium pairs on the first floor",
        &full,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
The first floor contains a hydrogen-compatible microchip and a lithium-compatible microchip.
The second floor contains a hydrogen generator.
The third floor contains a lithium generator.
The fourth floor contains nothing relevant.";

    #[test]
    fn parses_example_layout() {
        let (elems, gens, chips) = parse(EXAMPLE);
        assert_eq!(elems, vec!["hydrogen", "lithium"]);
        assert_eq!(gens, [1, 2, 0, 0, 0, 0, 0, 0]);
        assert_eq!(chips, [0, 0, 0, 0, 0, 0, 0, 0]);
    }

    /// The puzzle statement's worked example needs exactly 11 elevator stops.
    #[test]
    fn example_needs_eleven_steps() {
        let (elems, gens, chips) = parse(EXAMPLE);
        let start = pack(0, &gens, &chips, elems.len());
        assert!(safe(start, elems.len()));
        assert_eq!(min_steps(start, elems.len()), Some(11));
    }

    #[test]
    fn safety_rejects_bare_chip_on_any_floor_with_a_generator() {
        let (elems, _gens, _chips) = parse(EXAMPLE);
        let n = elems.len();
        // Both generators on floor two; hydrogen chip bare beside them whether
        // or not the elevator happens to be stopped on that floor.
        let bare_next_to_fgens = [0u8, 1, 1, 0, 0, 0, 0, 0]; // gens H@1 L@1
        let bare_chips = [1, 0, 0, 0, 0, 0, 0, 0]; // H chip @1 bare, L chip @0
        assert!(!safe(pack(0, &bare_next_to_fgens, &bare_chips, n), n));
        assert!(!safe(pack(1, &bare_next_to_fgens, &bare_chips, n), n));
        // Fully paired groups may share a floor.
        let paired_gens = [1, 1, 0, 0, 0, 0, 0, 0];
        let paired_chips = [1, 1, 0, 0, 0, 0, 0, 0];
        assert!(safe(pack(1, &paired_gens, &paired_chips, n), n));
    }
}