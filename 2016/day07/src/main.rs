//! Day 7: Internet Protocol Version 7
//!
//! Re-derived from the live statement (fetched 2026-12-05): an IPv7 address
//! supports TLS if it has an Autonomous Bridge Bypass Annotation (ABBA) —
//! "any four-character sequence which consists of a pair of two different
//! characters followed by the reverse of that pair, such as `xyyx` or
//! `abba`" — appearing outside square brackets ("hypernet sequences"), and
//! no ABBA may appear inside any hypernet sequence.
//!
//! Statement examples (verbatim):
//!   - `abba[mnop]qrst` supports TLS (`abba` outside square brackets)
//!   - `abcd[bddb]xyyx` does not (an ABBA within square brackets disqualifies
//!     the IP, even though `xyyx` sits outside)
//!   - `aaaa[qwer]tyui` does not (`aaaa` is invalid; the interior characters
//!     must be different)
//!   - `ioxxoj[asdfgh]zxcvbn` supports (`oxxo` is outside square brackets,
//!     even though it's within a larger string)
//! Question: "How many IPs in your puzzle input support TLS?"
//!
//! Part Two (revealed after Part One, fetched 2026-12-05): an IP supports
//! SSL if it has an Area-Broadcast Accessor (`ABA`, `xyx` with `x != y`)
//! anywhere in the supernet sequences and a corresponding Byte Allocation
//! Block (`BAB`, the mirror pair `yxy`) anywhere in the hypernet sequences.
//! Statement examples (verbatim):
//!   - `aba[bab]xyz` supports SSL
//!   - `xyx[xyx]xyx` does not (`xyx`, but no corresponding `yxy`)
//!   - `aaa[kek]eke` supports (`eke` supernet / `kek` hypernet; `aaa` is
//!     unrelated — the interior character must be different)
//!   - `zazbz[bzb]cdb` supports (`zbz` matches `bzb` even though it overlaps
//!     the unmatched `zaz`)
//! Question: "How many IPs in your puzzle input support SSL?"

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// True iff `s` contains a valid ABBA: a window `x y y x` with `x != y`.
fn has_abba(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    c.windows(4)
        .any(|w| w[0] == w[3] && w[1] == w[2] && w[0] != w[1])
}

/// Split an IPv7 address into its alternating non-hypernet and hypernet
/// runs. Hypernet content is whatever lies strictly between `[` and `]`.
fn sections(ip: &str) -> (Vec<&str>, Vec<&str>) {
    let b = ip.as_bytes();
    let mut outside: Vec<&str> = Vec::new();
    let mut inside: Vec<&str> = Vec::new();
    let mut start = 0;
    let mut in_hyper = false;
    for (i, &ch) in b.iter().enumerate() {
        if ch == b'[' && !in_hyper {
            outside.push(&ip[start..i]);
            start = i + 1;
            in_hyper = true;
        } else if ch == b']' && in_hyper {
            inside.push(&ip[start..i]);
            start = i + 1;
            in_hyper = false;
        }
    }
    // Inputs alternate properly; a trailing run is whichever bucket is open.
    if in_hyper {
        inside.push(&ip[start..]);
    } else {
        outside.push(&ip[start..]);
    }
    (outside, inside)
}

/// An IP supports TLS when some non-hypernet run holds an ABBA and no
/// hypernet run does.
fn supports_tls(ip: &str) -> bool {
    let (outside, inside) = sections(ip);
    !inside.iter().any(|s| has_abba(s)) && outside.iter().any(|s| has_abba(s))
}

/// Part One: how many IPs in the puzzle input support TLS.
fn part_a_tls_count(input: &str) -> usize {
    input.lines().filter(|line| !line.is_empty()).filter(|line| supports_tls(line)).count()
}

/// The `(outer, middle)` character pairs of every valid ABA (`x y x` with
/// `x != y`) in one run — collecting pairs instead of triples is what makes
/// "corresponding" work across overlapping windows.
fn abas(run: &str) -> HashSet<(char, char)> {
    let c: Vec<char> = run.chars().collect();
    c.windows(3)
        .filter(|w| w[0] == w[2] && w[0] != w[1])
        .map(|w| (w[0], w[1]))
        .collect()
}

/// An IP supports SSL when some supernet ABA's mirrored pair shows up as a
/// BAB in any hypernet run. A supernet ABA `x y x` corresponds to the
/// hypernet BAB `y x y`, i.e. a hypernet window whose (middle, outer) pair
/// equals the recorded (outer, middle) ABA pair.
fn supports_ssl(ip: &str) -> bool {
    let (outside, inside) = sections(ip);
    let pairs: HashSet<(char, char)> = outside.iter().flat_map(|s| abas(s)).collect();
    if pairs.is_empty() {
        return false;
    }
    inside.iter().any(|run| {
        let c: Vec<char> = run.chars().collect();
        c.windows(3)
            .any(|w| w[0] == w[2] && w[0] != w[1] && pairs.contains(&(w[1], w[0])))
    })
}

/// Part Two: how many IPs in the puzzle input support SSL.
fn part_b_ssl_count(input: &str) -> usize {
    input.lines().filter(|line| !line.is_empty()).filter(|line| supports_ssl(line)).count()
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
            return text.trim_end().to_string();
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    println!("Part A (IPs supporting TLS) : {}", part_a_tls_count(&input));
    println!("Part B (IPs supporting SSL) : {}", part_b_ssl_count(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All four worked examples, verbatim from the live statement.
    #[test]
    fn statement_examples() {
        assert!(supports_tls("abba[mnop]qrst"));
        assert!(!supports_tls("abcd[bddb]xyyx"));
        assert!(!supports_tls("aaaa[qwer]tyui"));
        assert!(supports_tls("ioxxoj[asdfgh]zxcvbn"));
    }

    /// All four worked examples, verbatim from the live statement.
    #[test]
    fn statement_examples_part_two() {
        assert!(supports_ssl("aba[bab]xyz"));
        assert!(!supports_ssl("xyx[xyx]xyx"));
        assert!(supports_ssl("aaa[kek]eke"));
        // `zaz` has no matching `aza`, but `zbz` matches `bzb` even though
        // the two overlap.
        assert!(supports_ssl("zazbz[bzb]cdb"));
    }

    /// An ABBA requires two DIFFERENT characters in the pair, and a window
    /// is exactly four consecutive characters.
    #[test]
    fn repeated_quad_is_not_an_abba() {
        assert!(!has_abba("aaaa"));
        assert!(has_abba("xyyx"));
        assert!(!has_abba("zz")); // shorter than one window
        assert!(!has_abba("abcdef")); // no mirror-pair window at all
        assert!(has_abba("abccba")); // `bccb` buried inside a longer run
    }

    /// An ABBA in ANY non-hypernet run counts (even a later one); mirrored
    /// quads like `bbbb` never qualify, inside or out.
    #[test]
    fn run_boundaries_are_honored() {
        assert!(supports_tls("zabc[mnop]xyyx")); // ABBA in the second outside run
        assert!(!supports_tls("qqrr[bbbb]qqzz")); // no valid ABBA anywhere
        assert!(!supports_tls("[abba]rest"));
        assert!(!supports_tls("rest[abba]"));
    }
}