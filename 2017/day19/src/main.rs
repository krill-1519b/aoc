use std::collections::{HashMap, HashSet};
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

/// One cell of the routing diagram. Lines are drawn with `|`, `-`, and `+`;
/// someone has also left uppercase LETTERS on the line ("someone has left
/// letters on the line"). Anything else is outside the statement's alphabet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Blank,
    Pipe, // '|'
    Wire, // '-'
    Cross, // '+'
    Letter(u8),
}

impl Cell {
    fn from_char(c: char) -> Option<Cell> {
        Some(match c {
            ' ' => Cell::Blank,
            '|' => Cell::Pipe,
            '-' => Cell::Wire,
            '+' => Cell::Cross,
            c if c.is_ascii_uppercase() => Cell::Letter(c as u8),
            _ => return None,
        })
    }

    /// "Lines (drawn with |, -, and +)" plus the letters left on them: any
    /// of these kinds keeps the packet travelling where it sits.
    fn is_line(&self) -> bool {
        !matches!(self, Cell::Blank)
    }
}

/// Parsed routing diagram, every row padded to the same width so cells can
/// be addressed flat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagram {
    pub rows: usize,
    pub cols: usize,
    cells: Vec<Cell>,
    /// Column of the single non-blank cell on the very top row — "starting
    /// by going down onto the only line connected to the top of the
    /// diagram".
    entry_col: usize,
}

impl Diagram {
    pub fn get(&self, r: usize, c: usize) -> Cell {
        self.cells[r * self.cols + c]
    }

    /// The packet's first move lands here, going down.
    pub fn entry(&self) -> (usize, usize) {
        (0, self.entry_col)
    }
}

/// Parse a routing diagram. Framing blank lines are tolerated (dropped); an
/// interior blank line, any character outside the diagram alphabet, or a top
/// row whose single connection is not a `|` yields `None`. Rows may have
/// unequal lengths in the source; all rows are space-padded on the right to
/// the longest row.
pub fn parse_diagram(input: &str) -> Option<Diagram> {
    let raw: Vec<&str> = input.lines().collect();
    let first = raw.iter().position(|l| !l.trim().is_empty())?;
    let last = raw.iter().rposition(|l| !l.trim().is_empty())?;
    if raw[first..=last].iter().any(|l| l.trim().is_empty()) {
        return None;
    }
    let rows_in: &[&str] = &raw[first..=last];
    let cols = rows_in.iter().map(|l| l.len()).max()?;
    let mut cells = Vec::with_capacity(rows_in.len() * cols);
    for row in rows_in {
        for c in 0..cols {
            let b = row.as_bytes().get(c).copied().unwrap_or(b' ');
            let ch = std::char::from_u32(b as u32)?;
            let cell = Cell::from_char(ch)?;
            cells.push(cell);
        }
    }
    // The top row must present exactly one connection point, and it is a
    // vertical pipe: the packet enters from just off the top, going down.
    let tops: Vec<usize> = (0..cols).filter(|&c| cells[c].is_line()).collect();
    if tops.len() != 1 || !matches!(cells[tops[0]], Cell::Pipe) {
        return None;
    }
    Some(Diagram {
        rows: rows_in.len(),
        cols,
        cells,
        entry_col: tops[0],
    })
}

/// Direction of travel through the diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

fn delta(d: Dir) -> (i64, i64) {
    match d {
        Dir::Up => (-1, 0),
        Dir::Down => (1, 0),
        Dir::Left => (0, -1),
        Dir::Right => (0, 1),
    }
}

/// The two turning options when going straight is no longer possible —
/// "only turn left or right when there's no other option" (and never back
/// the way you came).
fn sides(d: Dir) -> [Dir; 2] {
    match d {
        Dir::Up | Dir::Down => [Dir::Left, Dir::Right],
        Dir::Left | Dir::Right => [Dir::Up, Dir::Down],
    }
}

/// Advance the packet by one move. Returns the new position and direction,
/// or `None` when the path ends here ("follow this path until it reaches
/// the end ... and stop there"): neither the continuation nor either side
/// is a line. Where lines cross over each other the SAME direction wins
/// whenever it is still a line.
pub fn next_step(g: &Diagram, r: usize, c: usize, d: Dir) -> Option<(usize, usize, Dir)> {
    let try_dir = |dd: Dir| -> Option<(usize, usize)> {
        let (dr, dc) = delta(dd);
        let nr = (r as i64 + dr).try_into().ok()?;
        let nc = (c as i64 + dc).try_into().ok()?;
        if nr >= g.rows || nc >= g.cols {
            return None;
        }
        if g.get(nr, nc).is_line() {
            Some((nr, nc))
        } else {
            None
        }
    };
    if let Some(p) = try_dir(d) {
        return Some((p.0, p.1, d));
    }
    for sd in sides(d) {
        if let Some(p) = try_dir(sd) {
            return Some((p.0, p.1, sd));
        }
    }
    None
}

/// The packet's situation at any instant: where it is and which way it is
/// facing. Reaching the same situation twice means the future repeats
/// forever.
type Sit = (usize, usize, Dir);

/// Walk the whole path. Move 1 is the drop-in onto the entry `|`; the
/// returned vector holds one entry per landed cell, in landing order.
/// `Ok(..)` when the path has a genuine open end (the last entry is the
/// final resting cell); `Err(())` when a situation repeats before that
/// happens (a purely looping diagram, which has no part-one answer).
pub fn trace_path(g: &Diagram) -> Result<Vec<Sit>, ()> {
    let mut seen = HashSet::new();
    let mut sits = Vec::new();
    let mut pos = g.entry();
    let mut dir = Dir::Down;
    loop {
        let sit = (pos.0, pos.1, dir);
        if !seen.insert(sit) {
            return Err(());
        }
        sits.push(sit);
        match next_step(g, pos.0, pos.1, dir) {
            Some((nr, nc, nd)) => {
                pos = (nr, nc);
                dir = nd;
            }
            None => return Ok(sits),
        }
    }
}

/// Part One: "What letters will it see (in the order it would see them) if
/// it follows the path?" Collects every letter cell the packet lands on, in
/// landing order, until the open end of the path. A diagram whose path loops
/// forever has no such end — report `None`.
pub fn part_one(input: &str) -> Option<String> {
    let g = parse_diagram(input)?;
    let sits = trace_path(&g).ok()?;
    let mut out = String::new();
    for &(r, c, _) in &sits {
        if let Cell::Letter(l) = g.get(r, c) {
            out.push(l as char);
        }
    }
    Some(out)
}

/// Part Two: "The packet is curious how many steps it needs to go" — the
/// number of moves until it reaches the natural end of the path and stops
/// there, counting every landing, the initial drop-in included. Crossing a
/// cell the path already visited does not stop the count (the statement's
/// own walkthrough crosses row 3 at col 11 twice en route to F). Diagrams
/// whose path circles instead have no such end; those get the one-full-lap
/// count as the closest defined answer.
pub fn part_two(input: &str) -> Option<u64> {
    let g = parse_diagram(input)?;
    let mut seen: HashMap<Sit, u64> = HashMap::new();
    let mut pos = g.entry();
    let mut dir = Dir::Down;
    let mut steps: u64 = 1; // move 1: the drop-in onto the entry tube
    loop {
        let sit = (pos.0, pos.1, dir);
        if !seen.insert(sit, steps).is_none() {
            // This situation was met at an earlier step; landing HERE
            // again completes exactly one full lap.
            return Some(steps);
        }
        match next_step(&g, pos.0, pos.1, dir) {
            Some((nr, nc, nd)) => {
                pos = (nr, nc);
                dir = nd;
                steps += 1;
            }
            None => return Some(steps),
        }
    }
}

fn main() {
    let txt = load_input();
    match part_one(&txt) {
        Some(letters) => println!("Part A (letters seen on the path) : {letters}"),
        None => eprintln!("Part A: path loops, no open end"),
    }
    if let Some(n) = part_two(&txt) {
        println!("Part B (total steps taken) : {n}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The full statement example, pinned verbatim from the live page's
    /// code span (extracted programmatically from the fetched HTML; the
    /// span's trailing blank lines dropped). Every row is 16 characters
    /// wide.
    const STATEMENT_EXAMPLE: &str = "     |          \n     |  +--+    \n     A  |  C    \n F---|----E|--+ \n     |  |  |  D \n     +B-+  +--+ ";

    /// Full pin of the Part-One statement example: entry under the top `|`
    /// (row 0, col 5); "Starting at the only line touching the top of the
    /// diagram, it must go down, pass through A, and continue onward to
    /// the first +" — then "Travel right, up, and right, passing through B
    /// in the process", "Continue down (collecting C), right, and up
    /// (collecting D)", and "Finally, go all the way left through E and
    /// stopping at F". The letters it sees are ABCDEF.
    #[test]
    fn statement_example_walk() {
        let g = parse_diagram(STATEMENT_EXAMPLE).expect("statement example parses");
        assert_eq!((g.rows, g.cols), (6, 16));
        assert_eq!(g.entry(), (0, 5));
        // Letter positions pinned from the extracted block: A(2,5) B(5,6)
        // C(2,11) D(4,14) E(3,10) F(3,1).
        assert_eq!(g.get(2, 5), Cell::Letter(b'A'));
        assert_eq!(g.get(5, 6), Cell::Letter(b'B'));
        assert_eq!(g.get(2, 11), Cell::Letter(b'C'));
        assert_eq!(g.get(4, 14), Cell::Letter(b'D'));
        assert_eq!(g.get(3, 10), Cell::Letter(b'E'));
        assert_eq!(g.get(3, 1), Cell::Letter(b'F'));
        let sits = trace_path(&g).expect("the example path has a genuine end");
        assert_eq!(sits.len(), 38, "moves incl. the drop-in");
        assert_eq!(
            sits.first(),
            Some(&(0, 5, Dir::Down)),
            "drops in onto the top tube going down"
        );
        assert_eq!(
            sits.last(),
            Some(&(3, 1, Dir::Left)),
            "stops at F, still pointing left"
        );
        assert_eq!(part_one(STATEMENT_EXAMPLE), Some("ABCDEF".to_string()));
        // The plain-ending count variant agrees with the move census.
        assert_eq!(part_two(STATEMENT_EXAMPLE), Some(38));
    }

    /// The official Part-Two walkthrough pinned verbatim from the live
    /// page ("The packet is curious how many steps it needs to go"):
    /// "6 steps down (including the first line at the top of the diagram).
    /// 3 steps right. 4 steps up. 3 steps right. 4 steps down. 3 steps
    /// right. 2 steps up. 13 steps left (including the F it stops on).
    /// This would result in a total of 38 steps." Note the last run passes
    /// through col 11 a second time without stopping the count.
    #[test]
    fn statement_example_walkthrough_segments() {
        let g = parse_diagram(STATEMENT_EXAMPLE).expect("parses");
        let sits = trace_path(&g).expect("ends naturally");
        let mut segs: Vec<(Dir, usize)> = Vec::new();
        for &(_, _, d) in &sits {
            match segs.last_mut() {
                Some((ld, n)) if *ld == d => *n += 1,
                _ => segs.push((d, 1)),
            }
        }
        assert_eq!(
            segs,
            vec![
                (Dir::Down, 6),
                (Dir::Right, 3),
                (Dir::Up, 4),
                (Dir::Right, 3),
                (Dir::Down, 4),
                (Dir::Right, 3),
                (Dir::Up, 2),
                (Dir::Left, 13),
            ],
            "direction runs exactly as narrated"
        );
        assert_eq!(segs.iter().map(|&(_, n)| n).sum::<usize>(), 38);
    }

    /// "Sometimes, the lines cross over each other; in these cases, it
    /// needs to continue going the same direction, and only turn left or
    /// right when there's no other option." A downward packet at a `+`
    /// whose horizontal arms exist on BOTH sides must pass straight
    /// through, not turn.
    #[test]
    fn crossing_prefers_same_direction() {
        let d = "   |\n -+-\n   |";
        let g = parse_diagram(d).expect("crossing parses");
        let sits = trace_path(&g).expect("terminates");
        assert_eq!(
            &sits[..],
            &[(0, 3, Dir::Down), (1, 3, Dir::Down), (2, 3, Dir::Down)],
            "went straight through the + despite both arms being lines"
        );
        assert_eq!(part_one(d), Some(String::new()), "no letters on this path");
    }

    /// Turning happens at a forced junction only (never backwards), and
    /// letters are passive: walking THROUGH them changes nothing, they
    /// merely get collected.
    #[test]
    fn turns_only_when_forced_and_letters_are_passive() {
        let d = "  |  \n  +B--";
        let g = parse_diagram(d).expect("forced turn parses");
        let sits = trace_path(&g).expect("terminates");
        assert_eq!(
            &sits[..],
            &[
                (0, 2, Dir::Down),
                (1, 2, Dir::Down), // lands ON the + going down
                (1, 3, Dir::Right), // no exit below -> must turn, letter B
                (1, 4, Dir::Right),
                (1, 5, Dir::Right),
            ],
            "down onto the +, forced right through the letter B, ends at the wire tip"
        );
        assert_eq!(part_one(d), Some("B".to_string()));
        assert_eq!(part_two(d), Some(5), "drop-in included in the count");
    }

    /// Repeat-stop counting: this is the statement example with the open
    /// end welded shut — `|` added at (4,0), `-` filling (3,0) and (5,1)..(5,4),
    /// `+` at (5,0) — so the path circles forever after passing F. Note the
    /// weld deliberately leaves ONE ambiguous junction: approaching (5,5)
    /// from above offers both arms ((5,4) and (5,6)); `next_step`'s
    /// left-then-right side order resolves it deterministically, and the
    /// independent reference implements the same tie-break, so the numbers
    /// below pin the REPEAT-STOP mechanic (the situation first landed on at
    /// move 7 reappears at move 47: one full 40-move lap), not the
    /// tie-break itself.
    const WELDED_EXAMPLE: &str = "     |          \n     |  +--+    \n     A  |  C    \n-F---|----E|--+ \n|    |  |  |  D \n+----+B-+  +--+ ";

    #[test]
    fn repeat_stops_counting_once_a_situation_returns() {
        let g = parse_diagram(WELDED_EXAMPLE).expect("welded example parses");
        assert_eq!(trace_path(&g), Err(()), "no open end anymore");
        assert_eq!(part_one(WELDED_EXAMPLE), None);
        assert_eq!(part_two(WELDED_EXAMPLE), Some(47));
    }

    /// Parser rejection matrix: framing is fine; anything structural or
    /// outside the diagram alphabet breaks the listing.
    #[test]
    fn parser_rejects_bad_diagrams() {
        for bad in [
            "",
            "   \n\t ",         // only framing blanks
            "|\n\n|",           // interior blank line
            "| \na |\n-",       // lowercase letter
            "|1|\n|11|",        // digits
            " | \n|\t- ",       // tab inside a row
            "-|-",              // top row presents several connections
            "| |",              // two disjoint top connections
            "+|\n|+|",          // top connection is not a pipe...
            "A\n|\n|",          // ...nor is a letter on the top row
        ] {
            assert_eq!(parse_diagram(bad), None, "should reject {bad:?}");
        }
        // Unequal rows are space-padded on the right to the widest one.
        let d = parse_diagram("\n | \n|X| \n ").expect("ragged rows pad");
        assert_eq!((d.rows, d.cols), (2, 4));
        assert_eq!(d.entry(), (0, 1));
    }

    /// The served input: anchors pinned from the raw bytes.
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 40602, "exact byte length");
        let g = parse_diagram(&txt).expect("parses");
        assert_eq!((g.rows, g.cols), (200, 201));
        assert_eq!(g.entry(), (0, 163), "top entry column");
        // Ten distinct letters, each occurring exactly once (independent
        // census of the raw bytes), at their pinned coordinates.
        let want = [
            ('A', 170, 113),
            ('D', 77, 86),
            ('E', 60, 149),
            ('I', 94, 83),
            ('N', 121, 110),
            ('P', 192, 191),
            ('T', 67, 195),
            ('U', 63, 44),
            ('X', 148, 163),
            ('Y', 17, 56),
        ];
        let mut found: Vec<(char, usize, usize)> = Vec::new();
        for r in 0..g.rows {
            for c in 0..g.cols {
                if let Cell::Letter(l) = g.get(r, c) {
                    found.push(((l as char), r, c));
                }
            }
        }
        found.sort();
        assert_eq!(found, want, "letter census and coordinates");
    }

    /// End-to-end anchor, independently reproduced by a separate Node
    /// implementation over the same bytes: the path winds through all ten
    /// letters before ending at (67, 195) — precisely where letter T sits.
    #[test]
    fn real_input_part_one() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_one(&txt), Some("EPYDUXANIT".to_string()));
    }
}