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

/// One of the six adjacent-hex directions, using axial coordinates
/// (x, y) with an implicit third coordinate z = -(x + y):
///
///     n:(0,+1)  ne:(+1,0)  se:(+1,-1)
///     s:(0,-1)  sw:(-1,0)  nw:(-1,+1)
///
/// Opposite pairs cancel: n/s, ne/sw, se/nw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    N,
    NE,
    SE,
    S,
    SW,
    NW,
}

impl Dir {
    /// Exactly the six names from the puzzle statement; anything else
    /// (wrong case, stray punctuation, digits) is a bad token.
    pub fn parse(token: &str) -> Option<Dir> {
        match token {
            "n" => Some(Dir::N),
            "ne" => Some(Dir::NE),
            "se" => Some(Dir::SE),
            "s" => Some(Dir::S),
            "sw" => Some(Dir::SW),
            "nw" => Some(Dir::NW),
            _ => None,
        }
    }

    pub fn delta(self) -> (i64, i64) {
        match self {
            Dir::N => (0, 1),
            Dir::NE => (1, 0),
            Dir::SE => (1, -1),
            Dir::S => (0, -1),
            Dir::SW => (-1, 0),
            Dir::NW => (-1, 1),
        }
    }
}

/// Parse a comma-separated direction list. Framing whitespace around the
/// whole list and around individual tokens is allowed; empty tokens (e.g.
/// a leading or trailing comma), blank input, and unrecognized tokens
/// yield None.
pub fn parse_dirs(input: &str) -> Option<Vec<Dir>> {
    let compact: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for tok in compact.split(',') {
        out.push(Dir::parse(tok)?);
    }
    Some(out)
}

/// Cube-coordinate distance from the origin: (|x| + |y| + |z|) / 2 with
/// z = -(x + y). Always an integer because the three terms share parity.
pub fn hex_distance(x: i64, y: i64) -> i64 {
    let z = -(x + y);
    (x.abs() + y.abs() + z.abs()) / 2
}

/// Walk the path from the origin. Returns (final distance, farthest
/// distance reached at any step of the walk).
pub fn travel(dirs: &[Dir]) -> (i64, i64) {
    let (mut x, mut y) = (0i64, 0i64);
    let mut farthest = 0i64;
    for &d in dirs {
        let (dx, dy) = d.delta();
        x += dx;
        y += dy;
        farthest = farthest.max(hex_distance(x, y));
    }
    (hex_distance(x, y), farthest)
}

pub fn part_one(input: &str) -> Option<i64> {
    Some(travel(&parse_dirs(input)?).0)
}

pub fn part_two(input: &str) -> Option<i64> {
    Some(travel(&parse_dirs(input)?).1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement bullets, verbatim from the live page:
    ///   `ne,ne,ne` is `3` steps away.
    ///   `ne,ne,sw,sw` is `0` steps away (back where you started).
    ///   `ne,ne,s,s` is `2` steps away (`se,se`).
    ///   `se,sw,se,sw,sw` is `3` steps away (`s,s,sw`).
    #[test]
    fn statement_distance_examples() {
        for (path, want) in [
            ("ne,ne,ne", 3i64),
            ("ne,ne,sw,sw", 0),
            ("ne,ne,s,s", 2),
            ("se,sw,se,sw,sw", 3),
        ] {
            assert_eq!(part_one(path), Some(want), "{path}");
        }
        // The parenthetical shorthand routes in the same bullets land at
        // the identical spots.
        assert_eq!(part_one("se,se"), Some(2));
        assert_eq!(part_one("s,s,sw"), Some(3));
    }

    /// Every step followed by its opposite returns to the start.
    #[test]
    fn opposite_pairs_cancel() {
        for (a, b) in [
            (Dir::N, Dir::S),
            (Dir::NE, Dir::SW),
            (Dir::SE, Dir::NW),
        ] {
            assert_eq!(travel(&[a, b]), (0, 1));
            assert_eq!(travel(&[b, b, a]), (1, 2));
        }
    }

    /// Interleaved opposite pairs wander further than they end up:
    /// one step out and back, repeated, keeps "farthest" climbing while
    /// the final distance stays 0.
    #[test]
    fn farthest_tracks_intermediate_positions() {
        let dirs: Vec<Dir> = std::iter::repeat([Dir::NE, Dir::SW])
            .take(5)
            .flatten()
            .collect();
        assert_eq!(travel(&dirs), (0, 1));
        // Steady outward drift doubles on every doubling of the walk.
        let out = vec![Dir::SE; 4];
        assert_eq!(travel(&out), (4, 4));
        assert_eq!(travel(&vec![Dir::SE; 8]), (8, 8));
    }

    #[test]
    fn parser_rejects_bad_inputs() {
        for bad in [
            "",
            "   \t\n",
            ",",      // empty token
            "n,",     // trailing comma
            ",n",     // leading comma
            "n,,s",   // middle comma pair
            "N",      // wrong case
            "NE,SE",  // wrong case
            "n s",    // inner whitespace survives the strip
            "ne.s",   // stray punctuation
            "n,2",    // digits are not directions
            "nw,nww", // near-miss name
        ] {
            assert_eq!(parse_dirs(bad), None, "should reject {bad:?}");
            assert_eq!(part_one(bad), None, "part_one should reject {bad:?}");
            assert_eq!(part_two(bad), None, "part_two should reject {bad:?}");
        }
        // Framing whitespace anywhere is fine (the middle `n` is real).
        assert_eq!(
            parse_dirs("\n ne ,\tn\t,\nse "),
            Some(vec![Dir::NE, Dir::N, Dir::SE])
        );
        // All six names are recognized.
        let all = parse_dirs("n,ne,se,s,sw,nw").unwrap();
        assert_eq!(all, vec![Dir::N, Dir::NE, Dir::SE, Dir::S, Dir::SW, Dir::NW]);
        // The ordered tour loops home but swings out to distance 2 first.
        assert_eq!(travel(&all), (0, 2));
    }

    /// Real served input, pinned against the same bytes: 22109 raw bytes
    /// with a single trailing newline; 8223 tokens; exactly six distinct
    /// directions with the stated frequencies. Answers cross-checked
    /// against an independent Node implementation over the same bytes
    /// (which also reproduces all statement examples).
    #[test]
    fn real_input_shape_and_answers() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 22109);
        assert!(txt.ends_with('\n'));
        let dirs = parse_dirs(&txt).unwrap();
        assert_eq!(dirs.len(), 8223);
        let count = |d: Dir| dirs.iter().filter(|x| **x == d).count();
        assert_eq!(count(Dir::N), 1024);
        assert_eq!(count(Dir::NE), 1295);
        assert_eq!(count(Dir::SE), 1701);
        assert_eq!(count(Dir::S), 1536);
        assert_eq!(count(Dir::SW), 1331);
        assert_eq!(count(Dir::NW), 1336);
        assert_eq!(dirs.first(), Some(&Dir::NE), "first token");
        assert_eq!(dirs.last(), Some(&Dir::N), "last token");
        assert_eq!(part_one(&txt), Some(877));
        assert_eq!(part_two(&txt), Some(1622));
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!(
                "Part A (fewest steps required to reach him from where he started) : {}",
                a
            );
            println!(
                "Part B (steps away the furthest he ever got from his starting position) : {}",
                b
            );
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}