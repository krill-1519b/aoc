use std::collections::HashMap;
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

/// The program's mandated starting image, pinned verbatim from the live
/// statement (shown twice: as the definition of the size-3 pattern and
/// again as the walk-through's opening board).
pub const SEED: &str = ".#.\n..#\n###";

/// Parse the enhancement book. Framing blank lines are dropped; an interior
/// blank line, any deviation from `pattern => output` (single arrow, rows
/// over `/`), a non-square source not of size 2 or 3, an output of any size
/// other than source+1, a character other than `.`/`#`, or two rules whose
/// orientations overlap yields `None`. The returned table answers every
/// one of the eight orientations of each source pattern in O(1).
pub fn parse_rules(input: &str) -> Option<HashMap<String, String>> {
    let raw: Vec<&str> = input.lines().collect();
    let first = raw.iter().position(|l| !l.trim().is_empty())?;
    let last = raw.iter().rposition(|l| !l.trim().is_empty())?;
    if raw[first..=last].iter().any(|l| l.trim().is_empty()) {
        return None;
    }
    let mut table: HashMap<String, String> = HashMap::new();
    for line in &raw[first..=last] {
        let line = line.trim();
        let (src, dst) = line.split_once(" => ")?;
        let n_rows: Vec<&str> = src.split('/').collect();
        let n = n_rows.len();
        if !(2..=3).contains(&n) || n_rows.iter().any(|r| r.len() != n) {
            return None;
        }
        let d_rows: Vec<&str> = dst.split('/').collect();
        let m = d_rows.len();
        if m != n + 1 || d_rows.iter().any(|r| r.len() != m) {
            return None;
        }
        for r in n_rows.iter().chain(d_rows.iter()) {
            if !r.bytes().all(|b| b == b'.' || b == b'#') {
                return None;
            }
        }
        let out = d_rows.join("\n");
        let seen: Vec<Vec<String>> = orientations(n_rows.iter().map(|s| s.to_string()).collect());
        for pat in seen {
            let key = pat.join("\n");
            if table.insert(key, out.clone()).is_some() {
                return None; // overlapping orbits make matching ambiguous
            }
        }
    }
    Some(table)
}

/// All eight orientations (rotations x vertical mirror) of a square block,
/// deduplicated. The mirror axis choice is irrelevant: mirroring plus four
/// rotations generates the full dihedral orbit.
fn orientations(block: Vec<String>) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for root in [
        &block,
        &block.iter().rev().cloned().collect::<Vec<_>>(),
    ] {
        let mut cur = root.clone();
        for _ in 0..4 {
            if !out.iter().any(|o| o == &cur) {
                out.push(cur.clone());
            }
            cur = rotate90(&cur);
        }
    }
    out
}

fn rotate90(b: &[String]) -> Vec<String> {
    let n = b.len();
    (0..n)
        .map(|r| (0..n).map(|c| b[n - 1 - c].chars().nth(r).unwrap()).collect())
        .collect()
}

/// Apply ONE full enhancement pass. `Err(())` when some block has no rule
/// (the statement guarantees the book is complete for reachable boards; a
/// miss here means a corrupted rule book).
pub fn enhance(grid: &[String], table: &HashMap<String, String>) -> Result<Vec<String>, ()> {
    let n = grid.len();
    let (f, g) = if n % 2 == 0 { (2usize, 3usize) } else { (3, 4) };
    if n % f != 0 {
        return Err(());
    }
    let blocks = n / f;
    let mut rows = vec![String::with_capacity(g * blocks); n * g / f];
    for br in 0..blocks {
        let mut buf = vec![String::with_capacity(g * blocks); g];
        for _ in 0..g {
            buf.push(String::with_capacity(g * blocks));
        }
        for bc in 0..blocks {
            let key: Vec<String> =
                (0..f).map(|i| grid[br * f + i][bc * f..bc * f + f].to_string()).collect();
            let hit = table.get(&key.join("\n")).ok_or(())?.clone();
            let outs: Vec<&str> = hit.split('\n').collect();
            debug_assert_eq!(outs.len(), g);
            for i in 0..g {
                buf[i].push_str(outs[i]); // one full g-wide row per column block
            }
        }
        for i in 0..g {
            rows[br * g + i] = buf[i].clone();
        }
    }
    Ok(rows)
}

pub fn grid_of(text: &str) -> Vec<String> {
    text.lines().map(|s| s.to_string()).collect()
}

pub fn count_on(grid: &[String]) -> usize {
    grid.iter().map(|r| r.chars().filter(|&c| c == '#').count()).sum()
}

/// How many pixels are on after `iters` enhancement passes, starting from
/// the mandated size-3 pattern?
pub fn on_after(rules_text: &str, iters: usize) -> Option<usize> {
    let table = parse_rules(rules_text)?;
    let mut g = grid_of(SEED);
    for _ in 0..iters {
        g = enhance(&g, &table).ok()?;
    }
    Some(count_on(&g))
}

pub fn part_one(input: &str) -> Option<usize> {
    on_after(input, 5)
}

/// Live Part-Two prose (banked verbatim in `.qwen/tmp/day21_article_raw.html`,
/// fetched after Part One acceptance): "How many pixels stay on after 18
/// iterations?" — identical enhancement machinery, 18 passes instead of 5.
pub fn part_two(input: &str) -> Option<usize> {
    on_after(input, 18)
}

fn main() {
    let txt = load_input();
    match part_one(&txt) {
        Some(n) => println!("Part A (pixels on after 5 iterations) : {n}"),
        None => eprintln!("Part A: could not parse the rule book"),
    }
    match part_two(&txt) {
        Some(n) => println!("Part B (pixels on after 18 iterations) : {n}"),
        None => eprintln!("Part B: could not parse the rule book"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two-rule demonstration book, pinned verbatim from the live
    /// statement's fourth pre block.
    const EXAMPLE_RULES: &str =
        "../.# => ##./#../...\n.#./..#/### => #..#/..../..../#..#";

    /// Iteration one: the lone 3x3 matches the second rule → the 4x4 board
    /// of the sixth pre block, letter-for-letter.
    #[test]
    fn walkthrough_iteration_one() {
        let table = parse_rules(EXAMPLE_RULES).expect("example parses");
        let g = enhance(&grid_of(SEED), &table).expect("enhances");
        assert_eq!(g.join("\n"), "#..#\n....\n....\n#..#", "pre block 6");
    }

    /// Iteration two: four 2x2 squares, each needing a rotation/flip to hit
    /// `../.#`, joined into the ninth pre block — 12 pixels on, exactly the
    /// statement's final figure.
    #[test]
    fn walkthrough_iteration_two_and_final_count() {
        let table = parse_rules(EXAMPLE_RULES).expect("example parses");
        let g1 = enhance(&grid_of(SEED), &table).expect("first pass");
        let g2 = enhance(&g1, &table).expect("second pass");
        assert_eq!(
            g2.join("\n"),
            "##.##.\n#..#..\n......\n##.##.\n#..#..\n......",
            "pre block 9"
        );
        assert_eq!(count_on(&g2), 12, "statement: 12 pixels that are on");
    }

    /// The three pre-block diagrams: every orientation drawn in the
    /// statement resolves to the SAME rule output — the rotation/flip
    /// contract end-to-end.
    #[test]
    fn every_stated_orientation_matches_same_rule() {
        let table = parse_rules(EXAMPLE_RULES).expect("example parses");
        for pat in [
            ".#./..#/###",
            ".#./#../###",
            "#../#.#/##.",
            "###/..#/.#.",
        ] {
            let got = table.get(&pat.replace('/', "\n")).expect("orientation found");
            // All four stated variants belong to the ORBIT OF THE SECOND
            // RULE — its output is invariant across every orientation.
            assert_eq!(got, "#..#\n....\n....\n#..#", "output invariant for {pat}");
        }
        // All eight generated orientations really exist (no symmetry collapse).
        let o = orientations(vec![".#.".to_string(), "..#".to_string(), "###".to_string()]);
        assert_eq!(o.len(), 8);
    }

    /// Rule-book parser rejections: anything outside the stated grammar.
    #[test]
    fn parser_rejects_bad_books() {
        for bad in [
            "",
            "\n\n",
            "../.# => ##./#../...\n\n../.# => ##./#../...", // interior blank
            "../.# =>##./#../...",      // missing spaces around arrow
            "../.#  =>  ##./#../...",   // double space arrow
            "../.# => ##./#../..",      // ragged output
            "../.# => ##/#../...",      // short output row
            "..../##. => #",            // source not 2x2 or 3x3
            "a/b => c/d",               // wrong alphabet
            "../.# => ##./#../...z",    // junk char
            "../.#=> ##./#../...",      // no space before arrow
            "../.# => ##./#../...\n.#/.. => ##./#../...", // rotated twin of same rule = ambiguous
            "../.# => ##./#../...\n../.# => ..../.../...", // duplicate source
            "./., => .",                // nonsense
            "/../. => .",               // empty row piece
        ] {
            assert_eq!(parse_rules(bad), None, "should reject {bad:?}");
        }
        let ok = parse_rules("../.# => ##./#../...").expect("minimal book ok");
        // ../.# sits alone in its hash cell: rotations walk through ALL four
        // single-# 2x2 blocks, so one rule contributes a 4-way orbit — never
        // pretend it covers eight (that would need an asymmetric shape).
        assert_eq!(ok.len(), 4, "single-# 2x2 source has a 4-way orbit");
        // Framing blanks tolerated.
        assert!(parse_rules("\n../.# => ##./#../...\n\t\n").is_some());
    }

    /// Served rule book: anchors pinned from the raw bytes.
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 3696, "exact byte length");
        let n_lines = txt.lines().filter(|l| !l.trim().is_empty()).count();
        assert_eq!(n_lines, 108, "108 rules");
        let n2 = txt.lines().filter(|l| l.trim().split(" => ").next().unwrap().split('/').count() == 2).count();
        assert_eq!(n2, 6, "six 2x2 rules");
        let table = parse_rules(&txt).expect("served book parses cleanly");
        // Symmetric sources contribute fewer than 8 orientations, so only
        // bounds hold here; exact totals are re-derived by the Node xcheck.
        assert!((108..=864).contains(&table.len()), "orientations: {}", table.len());
        // First rule pinned verbatim from the served bytes (keys are built
        // with real newlines, never retyped escapes).
        let mut k = String::from("..");
        k.push('\n');
        k.push_str("..");
        let mut expect = String::from("...");
        expect.push('\n');
        expect.push_str("...");
        expect.push('\n');
        expect.push_str("###");
        assert_eq!(table.get(&k), Some(&expect));
    }

    /// Part-One anchor over the served book.
    #[test]
    fn real_input_part_one() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_one(&txt), Some(125)); // measured; pinned after Node xcheck
    }

    /// Part-Two anchor over the served book (live prose: 18 iterations). The
    /// board ends at 2187x2187; the count was reproduced by an independent
    /// Node orientation-map implementation over the same bytes.
    #[test]
    fn real_input_part_two() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_two(&txt), Some(1_782_917));
    }
}