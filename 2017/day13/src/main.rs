use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::PathBuf;

fn load_input() -> String {
    for base in [
        PathBuf::from("."),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    ] {
        let p = base.join("input.txt");
        if let Ok(s) = fs::read_to_string(&p) {
            return s;
        }
    }
    eprintln!("could not find input.txt");
    std::process::exit(1);
}

/// Recorded firewall: (depth, range) pairs. Range >= 2 because a scanner
/// moves back and forth within its range (a range-1 scanner could not).
pub fn parse_firewall(input: &str) -> Option<Vec<(u32, u32)>> {
    let all: Vec<&str> = input.lines().collect();
    // Blank lines may frame the block but not sit inside it.
    let first = all.iter().position(|l| !l.trim().is_empty())?;
    let last = all.iter().rposition(|l| !l.trim().is_empty()).unwrap();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut out = Vec::new();
    for line in &all[first..=last] {
        let (left, right) = line.split_once(':')?;
        let l = left.trim();
        let r = right.trim();
        if l.is_empty()
            || r.is_empty()
            || !l.chars().all(|c| c.is_ascii_digit())
            || !r.chars().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        let depth: u32 = l.parse().ok()?;
        let range: u32 = r.parse().ok()?;
        if range < 2 {
            return None;
        }
        if !seen.insert(depth) {
            return None; // same layer recorded twice
        }
        out.push((depth, range));
    }
    Some(out)
}

/// Scanner sweep period of a layer: one full down-up pass is
/// 2 * (range - 1) picoseconds, starting (and returning) at the top.
pub fn period(range: u32) -> u32 {
    2 * (range - 1)
}

/// Whether the scanner sits at the top of its layer at absolute time `t`.
pub fn at_top(depth: u32, range: u32, t: u64) -> bool {
    let _ = depth;
    t % period(range) as u64 == 0
}

/// Severity of a trip started after `wait` picoseconds: the packet enters
/// layer `d` at time `d + wait` and is caught exactly when a scanner is at
/// the top on entry (a scanner that only moves into the top afterwards
/// has no time to notice). Summed as depth * range per caught layer.
pub fn severity(firewall: &[(u32, u32)], wait: u64) -> Option<u64> {
    let mut total = 0u64;
    for &(depth, range) in firewall {
        if at_top(depth, range, wait + depth as u64) {
            total = total.checked_add(depth as u64 * range as u64)?;
        }
    }
    Some(total)
}

pub fn part_one(input: &str) -> Option<u64> {
    severity(&parse_firewall(input)?, 0)
}

/// Earliest wait (in picoseconds) whose trip passes every layer. Always
/// defined: forbidden waits form a zero-density union of residue classes,
/// so some valid wait exists below any bound; the scan checks the most
/// frequently catching layers first, so rejected waits fail fast.
pub fn part_two(input: &str) -> Option<u64> {
    let fw = parse_firewall(input)?;
    let mut layers: Vec<(u64, u64)> = fw
        .iter()
        .map(|&(d, r)| (d as u64, period(r) as u64))
        .collect();
    layers.sort_unstable_by_key(|x| x.1);
    let mut w = 0u64;
    loop {
        let clean = layers.iter().all(|&(d, p)| (w + d) % p != 0);
        if clean {
            return Some(w);
        }
        w = w.checked_add(1)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement example, verbatim from the live code span:
    ///   0: 3
    ///   1: 2
    ///   4: 4
    ///   6: 4
    const EXAMPLE: &str = "0: 3\n1: 2\n4: 4\n6: 4";

    #[test]
    fn statement_example_trip() {
        let fw = parse_firewall(EXAMPLE).unwrap();
        assert_eq!(fw.len(), 4);
        // "you are caught in layers 0 and 6" — and in layer 1 the scanner
        // only reaches the top AFTER the packet is already through.
        assert!(at_top(0, 3, 0));
        assert!(!at_top(1, 2, 1));
        assert!(!at_top(4, 4, 4));
        assert!(at_top(6, 4, 6));
        // "the trip severity is 0*3 + 6*4 = 24"
        assert_eq!(part_one(EXAMPLE), Some(24));
        assert_eq!(severity(&fw, 0), Some(24));
        // A one-picosecond delay changes exactly which layers catch: now
        // only layer 1 (time 2, top of its 2-picosecond sweep).
        assert_eq!(severity(&fw, 1), Some(1 * 2));
    }

    #[test]
    fn scanner_sweeps_are_periodic_from_the_top() {
        // range 3 -> period 4: top at t = 0, 4, 8, ...
        for t in [0u64, 4, 8, 12] {
            assert!(at_top(0, 3, t), "t={t}");
        }
        for t in [1u64, 2, 3, 5, 6, 7] {
            assert!(!at_top(0, 3, t), "t={t}");
        }
        // range 2 -> period 2: alternates every picosecond.
        assert!(at_top(0, 2, 0));
        assert!(!at_top(0, 2, 1));
        assert!(at_top(0, 2, 2));
        // The statement walk: range-4 scanner (period 6) is at the top at
        // picoseconds 0, 6, 12 — matching the drawn frames (ps 0 and 6
        // show [S] at the top of the depth-6 column; ps 4 shows [ ]).
        assert!(at_top(6, 4, 0));
        assert!(!at_top(6, 4, 4));
        assert!(at_top(6, 4, 6));
    }

    #[test]
    fn delays_shift_every_phase() {
        // Single layers: the wait just avoids the catching residues.
        assert_eq!(part_one("5: 3"), Some(0)); // 5 % 4 = 1: never caught
        assert_eq!(part_two("5: 3"), Some(0)); // so no delay needed
        assert_eq!(part_two("0: 2"), Some(1)); // top on every even second
        assert_eq!(part_two("0: 3"), Some(1)); // top at 0 (mod 4)
        // Full example: 10 is the first clean start (verified residue by
        // residue: 10 % 4 = 2, 11 % 2 = 1, 14 % 6 = 2, 16 % 6 = 4).
        let ex_fw = parse_firewall(EXAMPLE).unwrap();
        assert_eq!(part_two(EXAMPLE), Some(10));
        assert_eq!(severity(&ex_fw, 10), Some(0));
        // Every earlier wait gets caught by some layer. (A catch on layer
        // 0 scores nothing — depth 0 times any range is 0 — so this has
        // to inspect scanner positions, not the severity total.)
        for bad in 0..10u64 {
            let caught_somewhere = ex_fw
                .iter()
                .copied()
                .any(|(d, r)| at_top(d, r, bad + d as u64));
            assert!(caught_somewhere, "wait {bad} must catch somewhere");
        }
    }

    #[test]
    fn parser_rejects_bad_inputs() {
        for bad in [
            "",
            "   \t\n",
            "0:",       // missing range
            "0",        // missing colon and range
            ": 3",      // missing depth
            "a: 3",     // non-numeric depth
            "0: x",     // non-numeric range
            "-1: 3",    // signed depth
            "0: -3",    // signed range
            "0: 1",     // range below the movable minimum
            "0: 0",     // no scanning area at all
            "99999999999999999999: 3", // overflow
            "0: 3\n0: 4",   // same layer twice
            "0: 3\n\n1: 2", // interior blank line
            "0: 3: 4",      // junk after the range
        ] {
            assert_eq!(parse_firewall(bad), None, "should reject {bad:?}");
            assert_eq!(part_one(bad), None, "part_one should reject {bad:?}");
            assert_eq!(part_two(bad), None, "part_two should reject {bad:?}");
        }
        // Framing whitespace/newlines are fine; order is not significant.
        let fw = parse_firewall("\n 6 : 4 \t\n0: 3\n1: 2\n4 : 4\n").unwrap();
        assert_eq!(
            fw.into_iter().collect::<Vec<_>>(),
            vec![(6u32, 4), (0, 3), (1, 2), (4, 4)]
        );
    }

    /// Real served input, pinned against the same bytes: 286 raw bytes
    /// with a single trailing newline; 44 layers spanning depths 0..=98
    /// with ranges 2..=20. Answers cross-checked against an independent
    /// Node implementation over the same bytes (which reproduces the
    /// statement example, including its 24-severity trip and 10-ps wait).
    #[test]
    fn real_input_shape_and_answers() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 286);
        assert!(txt.ends_with('\n'));
        let fw = parse_firewall(&txt).unwrap();
        assert_eq!(fw.len(), 44);
        assert_eq!(
            fw.first().map(|x| x.to_owned()),
            Some((0u32, 3)),
            "first line '0: 3'"
        );
        assert_eq!(
            fw.last().map(|x| x.to_owned()),
            Some((98u32, 18)),
            "last line '98: 18'"
        );
        assert_eq!(fw.iter().map(|x| x.0).max().unwrap(), 98);
        assert_eq!(fw.iter().map(|x| x.1).min().unwrap(), 2);
        assert_eq!(fw.iter().map(|x| x.1).max().unwrap(), 20);
        let caught: Vec<u32> = fw
            .iter()
            .filter(|&&(d, r)| at_top(d, r, d as u64))
            .map(|&(d, _)| d)
            .collect();
        assert_eq!(caught, vec![0u32, 6, 10, 14, 66, 76]);
        assert_eq!(part_one(&txt), Some(2508));
        assert_eq!(part_two(&txt), Some(3913186));
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!(
                "Part A (severity of the whole trip if you leave immediately) : {}",
                a
            );
            println!(
                "Part B (fewest picoseconds to delay the packet to pass through without being caught) : {}",
                b
            );
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}