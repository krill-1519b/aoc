use std::env;
use std::fs;
use std::path::PathBuf;

/// Parameters printed in the puzzle input: the seed string (the starting
/// point of the extension algorithm) and where to read the password from
/// the extended string — `start` is the 1-indexed letter position ("the Nth
/// letter"), `length` how many letters the password holds.
#[derive(Debug, PartialEq)]
struct Params {
    seed: String,
    start: usize,
    length: usize,
}

/// Parse the three labelled lines in any order. A blank line is skipped,
/// anything else needs the "key: value" shape, and the input is malformed
/// unless all three fields end up present and sensible.
fn parse_params(input: &str) -> Option<Params> {
    let (mut seed, mut start, mut length) = (None, None, None);
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let (key, value) = line.split_once(':')?;
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        if value.is_empty() {
            return None;
        }
        match key.as_str() {
            "seed" => seed = Some(value.to_string()),
            "password start" => start = Some(value.parse().ok()?),
            "password length" => length = Some(value.parse().ok()?),
            _ => {}
        }
    }
    let p = Params {
        seed: seed?,
        start: start?,
        length: length?,
    };
    (!p.seed.is_empty() && p.start > 0 && p.length > 0).then_some(p)
}

/// One algorithm step: take the `n` letters starting at the nth letter of
/// the current string (1-indexed positions, i.e. char range `[n-1, n-1+n)`)
/// and append them in reverse order. The string only ever grows, so by step
/// n it has already absorbed steps 1..=n-1: length >= seed_len + (n-1)*n/2
/// >= n, the chunk is always fully present. Letters are ASCII, so byte and
/// char indices coincide; collect through chars so a stray multi-byte input
/// cannot panic the slice.
fn step(s: &mut String, n: usize) {
    let chunk: Vec<char> = s.chars().skip(n - 1).take(n).collect();
    debug_assert_eq!(chunk.len(), n, "string shorter than step number");
    for c in chunk.into_iter().rev() {
        s.push(c);
    }
}

/// Extend until the string can hold the password: keep running steps while
/// `s.len() < start + length - 1` (last needed 1-indexed position).
fn extend(seed: &str, start: usize, length: usize) -> (String, usize) {
    let target = start + length - 1;
    let mut s = seed.to_string();
    let mut n = 0usize;
    while s.len() < target {
        n += 1;
        step(&mut s, n);
    }
    (s, n)
}

/// Part A: run the extension algorithm over the seed until the password fits,
/// then read `length` letters starting at the `start`th letter (1-indexed).
fn part_one(input: &str) -> Option<String> {
    let p = parse_params(input)?;
    let (s, _) = extend(&p.seed, p.start, p.length);
    Some(s.chars().skip(p.start - 1).take(p.length).collect())
}

/// The protocol change of part two: "Password start" grows by this much.
const START_SHIFT: u64 = 100_000_000_000_000; // 1e14

/// Total string length after `k` steps: `seed_len + k(k+1)/2`.
fn length_after(seed_len: u64, k: u64) -> u64 {
    seed_len + k * (k + 1) / 2
}

/// Smallest `k` with `length_after(seed_len, k) >= p`; requires
/// `p > seed_len` (positions inside the seed have no step). Binary search —
/// a float estimate would silently lose precision at 1e14 positions.
fn step_for_position(p: u64, seed_len: u64) -> u64 {
    let mut lo = 0u64;
    let mut hi = 1u64;
    while length_after(seed_len, hi) < p {
        hi *= 2;
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if length_after(seed_len, mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}

/// The 1-indexed letter at position `p` in a sufficiently extended string,
/// without ever materializing the ~1e14-letter result. Each appendix only
/// re-emits letters drawn from positions `<= 2k-1` of the pre-step string
/// (the reversed chunk starts at the kth letter and spans k letters), so one
/// hop drops `p` into an earlier window — usually many orders of magnitude
/// lower — and a few hops reach the seed.
fn char_at(seed: &str, p: u64) -> char {
    let seed_len = seed.chars().count() as u64;
    let mut chars = seed.chars();
    let mut p = p;
    loop {
        if p <= seed_len {
            return chars.nth((p - 1) as usize).unwrap();
        }
        let k = step_for_position(p, seed_len);
        let prev = length_after(seed_len, k - 1);
        let off = p - prev - 1; // 0-based within step k's appendix
        debug_assert!(off < k as u64, "position not inside step {k}'s appendix");
        p = 2 * k - 1 - off; // source position in the pre-step string
    }
}

/// Part B: same algorithm with `start += START_SHIFT`, traced letter by
/// letter instead of simulated (the final string exceeds any addressable
/// memory at that offset).
fn part_two(input: &str) -> Option<String> {
    let p = parse_params(input)?;
    let start = p.start as u64 + START_SHIFT;
    let mut word = String::new();
    for j in 0..p.length as u64 {
        word.push(char_at(&p.seed, start + j));
    }
    Some(word)
}

fn main() {
    let raw = fs::read_to_string("input.txt")
        .or_else(|_| fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt")))
        .expect("day08 input.txt missing");
    match part_one(&raw) {
        Some(word) => println!("Part A (the pass password word): {word}"),
        None => panic!("unrecognised input format"),
    }
    match part_two(&raw) {
        Some(word) => println!("Part B (the new pass password word): {word}"),
        None => panic!("unrecognised input format"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8";

    #[test]
    fn parses_the_labelled_lines_in_order() {
        let p = parse_params(EXAMPLE).unwrap();
        assert_eq!(p.seed, "abcde");
        assert_eq!(p.start, 60usize);
        assert_eq!(p.length, 8usize);
    }

    #[test]
    fn parses_labels_out_of_order_and_case_insensitively() {
        let p = parse_params("PASSWORD LENGTH: 8\nSeed :   xz \npassword start: 3").unwrap();
        assert_eq!((p.seed, p.start, p.length), ("xz".to_string(), 3usize, 8usize));
    }

    #[test]
    fn malformed_inputs_are_rejected() {
        assert_eq!(parse_params(""), None);
        assert_eq!(parse_params("Seed: abcde\nPassword start: 60"), None);
        assert_eq!(parse_params("Seed:\nPassword start: 60\nPassword length: 8"), None);
        assert_eq!(parse_params("Seed: abcde\nPassword start: 0\nPassword length: 8"), None);
        assert_eq!(parse_params("Seed: abcde\nPassword start: 60\nPassword length: 0"), None);
        assert_eq!(parse_params("Seed: abcde\nPassword start: sixty\nPassword length: 8"), None);
    }

    #[test]
    fn statement_walkthrough_steps_match_the_diagram() {
        // Exact strings printed in the statement after each of steps 1..=11.
        let expected = [
            "abcdea",
            "abcdeacb",
            "abcdeacbedc",
            "abcdeacbedccaed",
            "abcdeacbedccaedebcae",
            "abcdeacbedccaedebcaecdebca",
            "abcdeacbedccaedebcaecdebcaaccdebc",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc",
        ];
        let mut s = String::from("abcde");
        for (i, want) in expected.iter().enumerate() {
            step(&mut s, i + 1);
            assert_eq!(s, *want, "step {}", i + 1);
        }
    }

    #[test]
    fn example_password_is_dceacbed_after_11_steps() {
        // 5 + 11*12/2 = 71 >= 67 (start+length-1); 10 steps give 60 < 67.
        let (s, steps) = extend("abcde", 60, 8);
        assert_eq!(steps, 11usize);
        assert_eq!(
            s,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
        assert_eq!(part_one(EXAMPLE), Some("dceacbed".into()));
    }

    #[test]
    fn a_much_longer_read_still_uses_only_appended_tail_letters() {
        // Reading past the original seed must never touch the initial 5
        // letters: extend just far enough and check the window is well clear.
        let (mut s, _) = extend("abcde", 60, 8);
        assert!(s.chars().count() >= 60 + 8 - 1);
        // Re-running one extra step leaves every earlier letter untouched.
        step(&mut s, 12);
        assert_eq!(s.chars().skip(59).take(8).collect::<String>(), "dceacbed");
    }

    #[test]
    fn real_input_gives_a_16_letter_word_from_58_steps() {
        let input = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt"))
            .expect("day08 input.txt missing");
        let p = parse_params(&input).unwrap();
        assert_eq!(
            (p.seed.as_str(), p.start, p.length),
            ("vnjqwtdb", 1683usize, 16usize)
        );
        let (s, steps) = extend(&p.seed, p.start, p.length);
        // 8 + 57*58/2 = 1661 < 1698 <= 8 + 58*59/2 = 1719
        assert_eq!(steps, 58usize);
        assert_eq!(s.chars().count(), 1719usize);
        assert_eq!(part_one(&input), Some("qvbdtwnjwqjdtwqv".into()));
    }

    #[test]
    fn part_two_statement_example_is_edebcaac() {
        // start 60 -> 10^14 + 60, same seed and length as part one's example.
        assert_eq!(part_two(EXAMPLE), Some("edebcaac".into()));
    }

    #[test]
    fn step_and_length_formulas_agree_with_full_simulation() {
        // L(k) = 5 + k(k+1)/2; verify against really stepping the example
        // seed up to step 200 (length 20050) at several checkpoints.
        let mut s = String::from("abcde");
        for k in 1..=200u64 {
            step(&mut s, k as usize);
            if k.is_power_of_two() || k == 200 {
                assert_eq!(s.len() as u64, length_after(5, k), "after step {k}");
            }
        }
        // spot-check traced letters against the simulated string:
        for pos in [7u64, 2_005, 20_050] {
            let want = s.chars().nth(pos as usize - 1).unwrap();
            assert_eq!(char_at("abcde", pos), want, "position {pos}");
        }
    }

    #[test]
    fn part_two_tracer_matches_simulation_at_modest_scale() {
        // The 1e14 offset cannot be simulated, so validate char_at at a
        // comparable *shape*: extend 'abcde' to ~step 1414 (length ~1e6) and
        // compare the traced window with the materialized one.
        const MOD_START: usize = 1_000_060;
        let target = MOD_START + 8 - 1;
        let mut s = String::from("abcde");
        let mut n = 0usize;
        while s.len() < target {
            n += 1;
            step(&mut s, n);
        }
        let sim: String = s[MOD_START - 1..MOD_START - 1 + 8].to_string();
        let tr: String = (0..8).map(|j| char_at("abcde", MOD_START as u64 + j)).collect();
        assert_eq!(tr, sim);
    }

    #[test]
    fn part_two_real_input_is_vbwtwnjvbdtqwnjv() {
        let input = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt"))
            .expect("day08 input.txt missing");
        assert_eq!(part_two(&input), Some("vbwtwnjvbdtqwnjv".into()));
    }
}