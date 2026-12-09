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

/// Aggregated statistics of one full stream scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StreamStats {
    /// Groups that opened (every `{` outside garbage).
    groups: u64,
    /// Total score: each group scores one more than its container; outermost is 1.
    total_score: u64,
    /// Characters inside garbage sequences, excluding `<`, `>` and every canceled `!X` pair.
    garbage_chars: u64,
    /// Deepest nesting ever reached.
    depth_max: u64,
}

/// Scan garbage whose opening `<` sits at index `start`. Returns the countable
/// character count and the index just past the closing `>`, or None when the
/// garbage never terminates (a dangling `!` at EOF fails here too). Canceling
/// works across swallowed structure: a `>` hidden behind `!` does not close
/// the garbage, and `{`, `}`, `,` seen inside it are mere data characters.
fn scan_garbage(c: &[char], start: usize) -> Option<(u64, usize)> {
    debug_assert_eq!(c.get(start), Some(&'<'));
    let mut t = start + 1;
    let mut n = 0u64;
    while t < c.len() {
        match c[t] {
            '!' => t += 2, // `!` ignores exactly the one character after it
            '>' => return Some((n, t + 1)),
            _ => {
                n = n.checked_add(1)?;
                t += 1;
            }
        }
    }
    None
}

/// Count the data characters of a self-contained garbage piece (`<...>` with
/// nothing left over after it closes).
pub fn garbage_chars(piece: &str) -> Option<u64> {
    let c: Vec<char> = piece.chars().collect();
    if c.first() != Some(&'<') {
        return None;
    }
    let (n, end) = scan_garbage(&c, 0)?;
    (end == c.len()).then_some(n)
}

/// Parse a whole stream: a single large top-level group containing nestable
/// groups and/or garbage. Blank characters are tolerated only as framing
/// outside all groups; any structural deviation yields None.
fn process_stream(input: &str) -> Option<StreamStats> {
    let c: Vec<char> = input.chars().collect();
    let mut depth: usize = 0;
    let mut sealed = false; // outermost group already closed
    let mut s = StreamStats {
        groups: 0,
        total_score: 0,
        garbage_chars: 0,
        depth_max: 0,
    };
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '{' => {
                if sealed {
                    return None; // the input is ONE big group, not several
                }
                depth += 1;
                s.groups = s.groups.checked_add(1)?;
                s.total_score = s.total_score.checked_add(depth as u64)?;
                s.depth_max = s.depth_max.max(depth as u64);
                i += 1;
            }
            '}' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
                sealed = depth == 0;
                i += 1;
            }
            ',' => {
                if depth == 0 {
                    return None;
                }
                i += 1;
            }
            '<' => {
                if depth == 0 {
                    return None; // garbage only appears inside groups
                }
                let (n, end) = scan_garbage(&c, i)?;
                s.garbage_chars = s.garbage_chars.checked_add(n)?;
                i = end;
            }
            '\t' | ' ' | '\r' | '\n' => {
                if depth != 0 {
                    return None; // blanks exist only as framing around the stream
                }
                i += 1;
            }
            _ => return None,
        }
    }
    (depth == 0 && sealed).then_some(s)
}

pub fn part_one(input: &str) -> Option<u64> {
    process_stream(input).map(|s| s.total_score)
}

pub fn part_two(input: &str) -> Option<u64> {
    process_stream(input).map(|s| s.garbage_chars)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every vector below was transcribed from integer code arrays extracted
    // programmatically from the live puzzle page (these snippets are easily
    // mis-typed by eye, so they are rebuilt from codes rather than retyped).
    fn codes(bytes: &[u8]) -> String {
        String::from_utf8(bytes.to_vec()).expect("ascii vector")
    }

    // Whole-stream bullets ("number of groups they contain"), verbatim shapes:
    const S_SOUP: [u8; 14] = [123, 60, 123, 125, 44, 123, 125, 44, 123, 123, 125, 125, 62, 125]; // 1 group (itself contains garbage)
    const S_A4: [u8; 17] = [123, 60, 97, 62, 44, 60, 97, 62, 44, 60, 97, 62, 44, 60, 97, 62, 125]; // 1 group
    const S_SUB: [u8; 25] = [123, 123, 60, 97, 62, 125, 44, 123, 60, 97, 62, 125, 44, 123, 60, 97, 62, 125, 44, 123, 60, 97, 62, 125, 125]; // 5 groups
    const S_BANG: [u8; 25] = [123, 123, 60, 33, 62, 125, 44, 123, 60, 33, 62, 125, 44, 123, 60, 33, 62, 125, 44, 123, 60, 97, 62, 125, 125]; // 2 groups (all but the last > are canceled)
    const C_EMPTY: [u8; 2] = [123, 125];
    const C_TRIPLE: [u8; 6] = [123, 123, 123, 125, 125, 125];
    const C_PAIRED: [u8; 7] = [123, 123, 125, 44, 123, 125, 125];
    const C_NESTED: [u8; 14] = [123, 123, 123, 125, 44, 123, 125, 44, 123, 123, 125, 125, 125, 125];

    #[test]
    fn statement_group_counts() {
        let cases: Vec<(String, u64)> = vec![
        (codes(&C_EMPTY), 1),
        (codes(&C_TRIPLE), 3),
        (codes(&C_PAIRED), 3),
        (codes(&C_NESTED), 6),
        (codes(&S_SOUP), 1),
        (codes(&S_A4), 1),
        (codes(&S_SUB), 5),
        (codes(&S_BANG), 2),
    ];
        for (stream, groups) in &cases {
            let stats = process_stream(stream).unwrap();
            assert_eq!(stats.groups, *groups, "groups for {stream}");
        }
        // The soup bullet: its garbage runs from the first < to the LAST >,
        // swallowing the brace soup (10 counted characters), so nothing inside
        // it ever opens a group.
        let soup = process_stream(&codes(&S_SOUP)).unwrap();
        assert_eq!(soup.total_score, 1);
        assert_eq!(soup.garbage_chars, 10);
        // The bang bullet: every "!" swallows a ">" past the apparent closer,
        // so the first garbage eats three pseudo-groups and only 2 real groups
        // remain (13 characters counted along the way).
        let bang = process_stream(&codes(&S_BANG)).unwrap();
        assert_eq!(bang.total_score, 3);
        assert_eq!(bang.garbage_chars, 13);
    }

    // Score bullets, verbatim: {} -> 1; {{{}}} -> 1+2+3=6; {{},{}} -> 1+2+2=5;
    // {{{},{},{{}}}} -> 1+2+3+3+3+4=16; {<a>x4} -> 1; {{<ab>}x4} -> 1+2+2+2+2=9;
    // S_BANG -> 1+2=3; S_A!AB -> 1+2=3.
    const S_AB: [u8; 29] = [123, 123, 60, 97, 98, 62, 125, 44, 123, 60, 97, 98, 62, 125, 44, 123, 60, 97, 98, 62, 125, 44, 123, 60, 97, 98, 62, 125, 125];
    const S_BANG_AB: [u8; 29] = [123, 123, 60, 97, 33, 62, 125, 44, 123, 60, 97, 33, 62, 125, 44, 123, 60, 97, 33, 62, 125, 44, 123, 60, 97, 98, 62, 125, 125];

    #[test]
    fn statement_total_scores() {
        let cases: Vec<(String, u64)> = vec![
        (codes(&C_EMPTY), 1),
        (codes(&C_TRIPLE), 6),
        (codes(&C_PAIRED), 5),
        (codes(&C_NESTED), 16),
        (codes(&S_A4), 1),
        (codes(&S_AB), 9),
        (codes(&S_BANG), 3),
        (codes(&S_BANG_AB), 3),
    ];
        for (stream, score) in &cases {
            assert_eq!(part_one(stream), Some(*score), "score for {stream}");
        }
    }

    // Self-contained garbage pieces from the first example list, with the
    // character counts the cancellation rules imply: empty -> 0;
    // <random characters> -> 17; <<<< > -> 3; <{!>}> -> 2 (the first > is
    // canceled, so the piece ends at the SECOND >); <!!> -> 0 (the second ! is
    // canceled, allowing the > to terminate); <!!!>> -> 0 (second ! and first
    // > are canceled); the quoted piece -> 10 (ends at the first >).
    const G_EMPTY: [u8; 2] = [60, 62];
    const G_RANDOM: [u8; 19] = [60, 114, 97, 110, 100, 111, 109, 32, 99, 104, 97, 114, 97, 99, 116, 101, 114, 115, 62];
    const G_LT: [u8; 5] = [60, 60, 60, 60, 62];
    const G_BRACE: [u8; 6] = [60, 123, 33, 62, 125, 62];
    const G_DBL: [u8; 4] = [60, 33, 33, 62];
    const G_TRIPLE: [u8; 6] = [60, 33, 33, 33, 62, 62];
    const G_QUOTED: [u8; 14] = [60, 123, 111, 34, 105, 33, 97, 44, 60, 123, 105, 60, 97, 62];

    #[test]
    fn statement_garbage_pieces() {
        let cases: Vec<(String, u64)> = vec![
        (codes(&G_EMPTY), 0),
        (codes(&G_RANDOM), 17),
        (codes(&G_LT), 3),
        (codes(&G_BRACE), 2),
        (codes(&G_DBL), 0),
        (codes(&G_TRIPLE), 0),
        (codes(&G_QUOTED), 10),
    ];
        for (piece, counted) in &cases {
            assert_eq!(garbage_chars(piece), Some(*counted), "garbage {piece}");
        }
        // Not self-contained / not garbage at all.
        assert_eq!(garbage_chars(""), None);
        assert_eq!(garbage_chars("abc"), None);
        assert_eq!(garbage_chars("<unclosed"), None);
        assert_eq!(garbage_chars("<a!"), None); // dangling cancel at EOF
        assert_eq!(garbage_chars("<a>tail"), None); // trailing content
    }

    #[test]
    fn rejects_structurally_bad_streams() {
        for bad in [
            "",           // no stream at all
            "   \n\t ",   // only framing whitespace
            "{}{}",       // two top-level groups: the input is ONE big group
            "{{",         // left open
            "}}",         // closes nothing
            "{x}",        // unknown structure
            "<a>",        // garbage at top level is not a group
            "\"}\\,",     // quotes and a bare comma outside any group
            "{<a>",       // garbage swallows the closing brace
            "<!!>{",      // starts with top-level garbage
            "{ }",        // whitespace inside a group
            "{}{",        // a new group after the outermost one closed
        ] {
            assert_eq!(part_one(bad), None, "should reject {bad:?}");
            assert_eq!(part_two(bad), None, "should reject {bad:?}");
        }
        // Framing whitespace around the single group is fine, and a lone comma
        // between zero items is tolerated (deviant inputs are not promised).
        assert_eq!(part_one("\n\t{} \r\n"), Some(1));
        assert_eq!(part_two("{,}"), Some(0));
    }

    // Real served input, pinned against the same bytes: 13270 raw bytes with a
    // single trailing newline; the stream itself is 13269 characters starting
    // with `{{{{{}},` and ending with eight closing braces. Answers
    // cross-checked against an independent Node scan over the same bytes:
    // total score 9251 over 1083 groups at max depth 17, 4322 garbage chars.
    #[test]
    fn real_input_shape_and_answers() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 13270);
        let stream = txt.strip_suffix('\n').expect("single trailing newline");
        assert_eq!(stream.len(), 13269);
        assert!(!txt.contains('\r') && !stream.contains('\n'));
        assert!(stream.starts_with("{{{{{}},"));
        assert!(stream.ends_with("}}}}}}}}"));
        let stats = process_stream(&txt).expect("served input parses");
        assert_eq!(stats.groups, 1083);
        assert_eq!(stats.total_score, 9251);
        assert_eq!(stats.garbage_chars, 4322);
        assert_eq!(stats.depth_max, 17);
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!(
                "Part A (total score for all groups in the stream) : {}",
                a
            );
            println!(
                "Part B (characters found within garbage) : {}",
                b
            );
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}