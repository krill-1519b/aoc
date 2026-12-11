use std::collections::HashSet;
use std::env;
use std::fs;

/// A parsed puzzle: initial plant positions and the full rule table.
/// Rule table indexed by the five-bit window pattern (leftmost pot is the
/// high bit): index = p0*16 + p1*8 + p2*4 + p3*2 + p4.
pub struct Puzzle {
    pub plants: HashSet<i64>,
    pub rules: [bool; 32],
}

impl Puzzle {
    /// Run `gens` generations from scratch and return the sum of pot numbers.
    fn sum_after(&self, gens: i64) -> i64 {
        let mut cur = self.plants.clone();
        for _ in 0..gens {
            cur = step(&cur, &self.rules);
        }
        cur.iter().sum()
    }
}

/// Window pattern index for pot p over the five pots p-2..=p+2.
fn window(plants: &HashSet<i64>, p: i64) -> usize {
    let mut idx = 0usize;
    for dp in -2i64..=2 {
        idx <<= 1;
        if plants.contains(&(p + dp)) {
            idx |= 1;
        }
    }
    idx
}

/// One generation. Candidate pots are the current span widened by two on
/// each side; a plant can only appear there unless the all-empty pattern
/// itself produces a plant (which would spread forever — rejected at parse).
fn step(plants: &HashSet<i64>, rules: &[bool; 32]) -> HashSet<i64> {
    assert!(!rules[0], "all-empty pattern would spread infinitely");
    let min = plants.iter().min().copied().unwrap_or(0) - 2;
    let max = plants.iter().max().copied().unwrap_or(0) + 2;
    let mut next = HashSet::new();
    for p in min..=max {
        if rules[window(plants, p)] {
            next.insert(p);
        }
    }
    next
}

/// Parses the notes format: an `initial state:` line followed by
/// `<five chars> => <#|.>` rule lines (framing whitespace tolerated; blank
/// lines ignored; every rule line must be well-formed; no duplicates).
pub fn parse(input: &str) -> Puzzle {
    let mut plants = HashSet::new();
    let mut rules = [false; 32];
    let mut seen = [false; 32];
    let mut seen_initial = false;
    let mut n_rules = 0usize;
    for (lineno, raw) in input.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if !seen_initial {
            let state = line
                .strip_prefix("initial state:")
                .unwrap_or_else(|| panic!("line {}: expected 'initial state:'", lineno + 1))
                .trim();
            assert!(
                !state.is_empty() && state.chars().all(|c| c == '#' || c == '.'),
                "line {}: bad initial state",
                lineno + 1
            );
            for (i, c) in state.chars().enumerate() {
                if c == '#' {
                    plants.insert(i as i64);
                }
            }
            seen_initial = true;
            continue;
        }
        let (pat, out) = line
            .split_once("=>")
            .unwrap_or_else(|| panic!("line {}: expected '<pattern> => <outcome>'", lineno + 1));
        let pat = pat.trim();
        let out = out.trim();
        assert_eq!(pat.len(), 5, "line {}: pattern must be 5 chars", lineno + 1);
        assert!(
            pat.chars().all(|c| c == '#' || c == '.'),
            "line {}: pattern must be # or .",
            lineno + 1
        );
        assert!(out.len() == 1 && (out == "#" || out == "."), "line {}: bad outcome", lineno + 1);
        let mut idx = 0usize;
        for c in pat.chars() {
            idx = idx * 2 + if c == '#' { 1 } else { 0 };
        }
        assert!(!seen[idx], "line {}: duplicate pattern {}", lineno + 1, pat);
        seen[idx] = true;
        rules[idx] = out == "#";
        n_rules += 1;
    }
    assert!(seen_initial, "no 'initial state:' line found");
    assert!(n_rules > 0, "no rule lines found");
    Puzzle { plants, rules }
}

/// Sorted plant positions of one generation.
fn positions(plants: &HashSet<i64>) -> Vec<i64> {
    let mut v: Vec<i64> = plants.iter().copied().collect();
    v.sort_unstable();
    v
}

/// FNV-style hash of the translation-normalized shape (positions minus the
/// leftmost pot), so whole-configuration translates collide.
fn shape_hash(v: &[i64]) -> u64 {
    let min = v[0];
    let mut h: u64 = 0xcbf29ce484222325;
    for x in v {
        for b in (x - min).to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// True when `next` is exactly `prev` shifted right/left by `d`.
fn is_translate(prev: &[i64], next: &[i64], d: i64) -> bool {
    prev.len() == next.len() && prev.iter().zip(next).all(|(a, b)| *b == *a + d)
}

/// Sum of pot numbers after exactly `n` generations.
///
/// Beyond a short transient the colony settles into a traveling wave: some
/// generation repeats an earlier shape shifted by a constant drift `d` every
/// `p` generations. Because `step` commutes with translation, one exact
/// repetition proves the wave travels forever — thereafter every generation
/// of each phase is the stored phase shifted further along, so the grand sum
/// is plain arithmetic instead of fifty billion simulations.
pub fn sum_at(puzzle: &Puzzle, n: i64) -> i64 {
    const MAX_P: i64 = 500;
    const MAX_GEN: usize = 5000;

    let mut gens: Vec<Vec<i64>> = vec![positions(&puzzle.plants)];
    let mut first_of_shape: std::collections::HashMap<u64, usize> = std::collections::HashMap::new();
    first_of_shape.insert(shape_hash(&gens[0]), 0usize);
    let mut cur = puzzle.plants.clone();

    let mut g: i64 = 0;
    loop {
        if g == n {
            return gens.last().unwrap().iter().sum();
        }
        cur = step(&cur, &puzzle.rules);
        let v = positions(&cur);
        let h = shape_hash(&v);
        // Exact translational repetition? Determinism then locks it in forever.
        if let Some(&g0) = first_of_shape.get(&h) {
            let per = g + 1 - g0 as i64;
            if per <= MAX_P {
                let d = v[0] - gens[g0][0];
                if is_translate(&gens[g0], &v, d) && n >= g0 as i64 {
                    let m = n - (g0 as i64);
                    let k = m / per;
                    let r = (m % per) as usize;
                    let phase = &gens[g0 + r];
                    return phase.iter().sum::<i64>() + k * d * phase.len() as i64;
                }
            }
        }
        first_of_shape.entry(h).or_insert(gens.len());
        gens.push(v);
        g += 1;
        assert!(gens.len() <= MAX_GEN, "no traveling wave detected within {} generations", MAX_GEN);
    }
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
    let puzzle = parse(&load_input());
    let sum = puzzle.sum_after(20);
    println!("Part A (sum after 20 generations): {}", sum);
    let big = sum_at(&puzzle, 50_000_000_000);
    println!("Part B (sum after 50 billion generations): {}", big);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
initial state: #..#.#..##......###...###

...## => #
..#.. => #
.#... => #
.#.#. => #
.#.## => #
.##.. => #
.#### => #
#.#.# => #
#.### => #
##.#. => #
##.## => #
###.. => #
###.# => #
####. => #
";

    #[test]
    fn example_after_one_generation() {
        // Statement: "After one generation, only seven plants remain."
        let p = parse(EXAMPLE);
        let s = step(&p.plants, &p.rules);
        assert_eq!(s.len(), 7);
    }

    #[test]
    fn example_sum_after_20_generations() {
        // Statement walk: furthest left -2, furthest right 34, sum 325.
        let p = parse(EXAMPLE);
        assert_eq!(p.sum_after(20), 325);
        let mut cur = p.plants.clone();
        for _ in 0..20 {
            cur = step(&cur, &p.rules);
        }
        let lo = *cur.iter().min().unwrap();
        let hi = *cur.iter().max().unwrap();
        assert_eq!((lo, hi), (-2, 34));
    }

    #[test]
    fn sum_after_leaves_puzzle_untouched() {
        // Regression: a mutating sum_after silently shifted every later
        // computation off by however many generations it had run.
        let p = parse(&load_input());
        let before = p.plants.clone();
        let _ = p.sum_after(20);
        assert_eq!(p.plants, before);
    }

    #[test]
    fn traveling_wave_matches_naive_on_example() {
        // The extrapolation path must agree with brute force at every scale
        // the statement anchors and beyond.
        let p = parse(EXAMPLE);
        assert_eq!(sum_at(&p, 20), 325);
        assert_eq!(sum_at(&p, 100), sum_after_naive(&p, 100));
        assert_eq!(sum_at(&p, 400), sum_after_naive(&p, 400));
    }

    /// Straightforward generation-by-generation simulation (test oracle).
    fn sum_after_naive(p: &Puzzle, gens: i64) -> i64 {
        let mut cur = p.plants.clone();
        for _ in 0..gens {
            cur = step(&cur, &p.rules);
        }
        cur.iter().sum()
    }

    #[test]
    fn real_input_part_a_anchor_and_wave_agreement() {
        let p = parse(&load_input());
        // Server-accepted Part One answer.
        assert_eq!(sum_at(&p, 20), 4200);
        // Extrapolation must match brute force well past any transient.
        assert_eq!(sum_at(&p, 300), sum_after_naive(&p, 300));
        assert_eq!(sum_at(&p, 900), sum_after_naive(&p, 900));
        assert_eq!(sum_at(&p, 3000), sum_after_naive(&p, 3000));
    }

    #[test]
    fn parses_full_rule_table() {
        // The real input carries all 32 combinations; parse must accept it.
        let input = load_input();
        let p = parse(&input);
        // Real input carries all 32 combinations; 17 produce a plant.
        assert_eq!(p.rules.iter().filter(|r| **r).count(), 17);
        assert!(!p.plants.is_empty());
    }

    #[test]
    #[should_panic(expected = "duplicate pattern")]
    fn rejects_duplicate_patterns() {
        parse("initial state: #\n\n..... => .\n..... => .\n");
    }
}