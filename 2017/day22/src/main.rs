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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dir {
    N,
    E,
    S,
    W,
}

use Dir::*;

impl Dir {
    /// Left turn as pinned by the statement walk-through: the carrier starts
    /// facing up on a clean node, turns left, infects, and moves LEFT on the
    /// screen — i.e. N->W->S->E->N (counter-clockwise). The mirrored reading
    /// (N->E->...) reproduces the small figures but breaks the 10000-burst
    /// anchor (5577 vs the stated 5587).
    fn left(self) -> Dir {
        match self {
            N => W,
            W => S,
            S => E,
            E => N,
        }
    }
    fn right(self) -> Dir {
        match self {
            N => E,
            E => S,
            S => W,
            W => N,
        }
    }
    fn step(self, p: (i64, i64)) -> (i64, i64) {
        match self {
            N => (p.0 - 1, p.1),
            S => (p.0 + 1, p.1),
            W => (p.0, p.1 - 1),
            E => (p.0, p.1 + 1),
        }
    }
}

/// Parse the diagnosis map: every line must be non-empty after trimming and
/// contain only `.`/`#`, all of equal width. Returns the infected nodes as
/// coordinates RELATIVE to the map centre (floor division), plus the raw row
/// count for shape assertions.
pub fn parse_map(input: &str) -> Option<(HashSet<(i64, i64)>, usize)> {
    let all: Vec<&str> = input.lines().collect();
    let first = all.iter().position(|l| !l.trim().is_empty())?;
    let last = all.iter().rposition(|l| !l.trim().is_empty())?;
    let raw = &all[first..=last];
    if raw.iter().any(|l| l.trim().is_empty()) {
        return None; // interior blank line
    }
    let w = raw[0].len();
    if raw.iter().any(|l| l.len() != w) {
        return None;
    }
    let h = raw.len();
    let (cr, cc) = (h as i64 / 2, w as i64 / 2);
    let mut infected = HashSet::new();
    for (r, line) in raw.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            match ch {
                '#' => {
                    infected.insert((r as i64 - cr, c as i64 - cc));
                }
                '.' => {}
                _ => return None,
            }
        }
    }
    Some((infected, h))
}

/// One burst, exactly in the statement's order: turn (right on infected,
/// left on clean), THEN flip the current node, THEN move forward one node in
/// the NEW facing. Returns whether this burst infected a node.
fn burst(infected: &mut HashSet<(i64, i64)>, pos: &mut (i64, i64), dir: &mut Dir) -> bool {
    let was_infected = infected.contains(pos);
    *dir = if was_infected { dir.right() } else { dir.left() };
    if was_infected {
        infected.remove(pos);
        *pos = dir.step(*pos);
        false
    } else {
        infected.insert(*pos);
        *pos = dir.step(*pos);
        true
    }
}

/// Number of bursts that caused an infection within `bursts` total bursts.
/// Nodes infected at the start are never counted (a burst on them cleans).
pub fn infections_after(map_text: &str, bursts: usize) -> Option<usize> {
    let (mut infected, _) = parse_map(map_text)?;
    let mut pos = (0, 0);
    let mut dir = Dir::N;
    let mut count = 0;
    for _ in 0..bursts {
        if burst(&mut infected, &mut pos, &mut dir) {
            count += 1;
        }
    }
    Some(count)
}

pub fn part_one(input: &str) -> Option<usize> {
    infections_after(input, 10_000)
}

/// Part-Two node states, in evolution order (live statement): clean nodes
/// become weakened, weakened become infected, infected become flagged,
/// flagged become clean. Absent from the map == clean.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Clean = 0,
    Weak = 1,
    Inf = 2,
    Flag = 3,
}

use State::*;

/// Pack two signed coordinates (each comfortably inside +-10^7 here) into one
/// 64-bit key: r in the high 32 bits (two's complement), c in the low 32.
fn key(r: i64, c: i64) -> u64 {
    (((r as i64) as u64) << 32) | (c as u32 as u64)
}

/// Evolved burst: turn per the CURRENT node's state (clean LEFT, weakened
/// straight, infected RIGHT, flagged REVERSE), advance the state one step
/// along the evolution chain, then move forward in the new facing. Returns
/// whether this burst caused an infection (weakened -> infected).
fn burst_evolved(
    states: &mut HashMap<u64, State>,
    pos: &mut (i64, i64),
    dir: &mut Dir,
) -> bool {
    let k = key(pos.0, pos.1);
    let s = *states.get(&k).unwrap_or(&Clean);
    *dir = match s {
        Clean => dir.left(),
        Weak => *dir,
        Inf => dir.right(),
        Flag => match *dir {
            N => S,
            S => N,
            E => W,
            W => E,
        },
    };
    let infected_now = match s {
        Clean => {
            states.insert(k, Weak);
            false
        }
        Weak => {
            states.insert(k, Inf);
            true
        }
        Inf => {
            states.insert(k, Flag);
            false
        }
        Flag => {
            states.remove(&k);
            false
        }
    };
    *pos = dir.step(*pos);
    infected_now
}

/// Number of infection-causing bursts under the PART-TWO evolution rules.
pub fn infections_after_evolved(map_text: &str, bursts: usize) -> Option<usize> {
    let (infected, _) = parse_map(map_text)?;
    let mut states: HashMap<u64, State> = HashMap::with_capacity(infected.len());
    for &(r, c) in &infected {
        states.insert(key(r, c), Inf);
    }
    let mut pos = (0, 0);
    let mut dir = Dir::N;
    let mut count = 0;
    for _ in 0..bursts {
        if burst_evolved(&mut states, &mut pos, &mut dir) {
            count += 1;
        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<usize> {
    infections_after_evolved(input, 10_000_000)
}

fn main() {
    let txt = load_input();
    match part_one(&txt) {
        Some(n) => println!("Part A (infections after 10000 bursts) : {n}"),
        None => eprintln!("Part A: could not parse the map"),
    }
    match part_two(&txt) {
        Some(n) => println!("Part B (infections after 10000000 bursts, evolved) : {n}"),
        None => eprintln!("Part B: could not parse the map"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's example map, verbatim.
    const EXAMPLE: &str = "..#\n#..\n...";

    /// Statement: "After the above actions, a total of 7 bursts of activity
    /// had taken place. Of them, 5 bursts of activity caused an infection."
    #[test]
    fn example_seven_bursts_five_infections() {
        assert_eq!(infections_after(EXAMPLE, 7), Some(5));
    }

    /// Statement: after 70 bursts the carrier faces up again and
    /// "41 bursts of activity caused an infection".
    #[test]
    fn example_seventy_bursts_forty_one_infections() {
        assert_eq!(infections_after(EXAMPLE, 70), Some(41));
    }

    /// Statement: "After a total of 10000 bursts of activity, 5587 bursts
    /// will have caused an infection." This is the decisive anchor: it
    /// separates the two chirality readings that agree on the small figures.
    #[test]
    fn example_ten_thousand_bursts() {
        assert_eq!(infections_after(EXAMPLE, 10_000), Some(5587));
    }

    /// Turning contract pinned from the walk-through prose: starting up on a
    /// clean node, one burst ends facing WEST one cell to the left.
    #[test]
    fn first_burst_turns_left_and_moves_west() {
        let mut infected: HashSet<(i64, i64)> = HashSet::new();
        let mut pos = (0, 0);
        let mut dir = Dir::N;
        assert!(burst(&mut infected, &mut pos, &mut dir));
        assert_eq!(dir, Dir::W);
        assert_eq!(pos, (0, -1));
        assert!(infected.contains(&(0, 0)));
    }

    /// Parser rejections: ragged rows, empty/blank lines, foreign glyphs.
    #[test]
    fn parser_rejects_bad_maps() {
        for bad in ["", "\n\n", ".#.\n#.", "...\n..z\n...", " .#.\n#..\n..."] {
            assert_eq!(parse_map(bad), None, "should reject {bad:?}");
        }
        // Leading/trailing framing newlines tolerated.
        assert!(parse_map("\n.#.\n###\n\n").is_some());
    }

    /// Served input shape: 25 rows of 25 chars (odd — centre unambiguous).
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 650, "exact byte length");
        let rows: Vec<&str> = txt.lines().collect();
        assert_eq!(rows.len(), 25, "25 rows");
        assert!(rows.iter().all(|r| r.len() == 25 && r.bytes().all(|b| b == b'.' || b == b'#')));
        let (infected, h) = parse_map(&txt).expect("served map parses");
        assert_eq!(h, 25);
        assert_eq!(infected.len(), txt.chars().filter(|&c| c == '#').count());
    }

    /// Part-One anchor over the served book.
    #[test]
    fn real_input_part_one() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_one(&txt), Some(5176)); // measured; server-verified
    }

    /// Evolved turning/state matrix, straight from the Part-Two prose:
    /// clean LEFT+weaken, weakened STRAIGHT+infect, infected RIGHT+flag,
    /// flagged REVERSE+clean. Each case gets a fresh map and carrier.
    #[test]
    fn evolved_turn_and_state_matrix() {
        // clean -> turns LEFT, weakens the node, moves west; not an infection.
        {
            let mut s: HashMap<u64, State> = HashMap::new();
            let mut pos = (0, 0);
            let mut dir = Dir::N;
            assert!(!burst_evolved(&mut s, &mut pos, &mut dir));
            assert_eq!(dir, Dir::W);
            assert_eq!(pos, (0, -1));
            assert_eq!(s[&key(0, 0)], Weak);
        }
        // weakened -> NO turn, infects (the counted event), moves forward.
        {
            let mut s: HashMap<u64, State> = HashMap::new();
            s.insert(key(0, 0), Weak);
            let mut pos = (0, 0);
            let mut dir = Dir::W;
            assert!(burst_evolved(&mut s, &mut pos, &mut dir));
            assert_eq!(dir, Dir::W);
            assert_eq!(pos, (0, -1));
            assert_eq!(s[&key(0, 0)], Inf);
        }
        // infected -> turns RIGHT, flags the node; not an infection.
        {
            let mut s: HashMap<u64, State> = HashMap::new();
            s.insert(key(0, 0), Inf);
            let mut pos = (0, 0);
            let mut dir = Dir::N;
            assert!(!burst_evolved(&mut s, &mut pos, &mut dir));
            assert_eq!(dir, Dir::E);
            assert_eq!(pos, (0, 1));
            assert_eq!(s[&key(0, 0)], Flag);
        }
        // flagged -> REVERSES direction, cleans the node; not an infection.
        {
            let mut s: HashMap<u64, State> = HashMap::new();
            s.insert(key(0, 0), Flag);
            let mut pos = (0, 0);
            let mut dir = Dir::E;
            assert!(!burst_evolved(&mut s, &mut pos, &mut dir));
            assert_eq!(dir, Dir::W);
            assert_eq!(pos, (0, -1));
            assert!(!s.contains_key(&key(0, 0)));
        }
    }

    /// Statement: "Of the first 100 bursts, 26 will result in infection."
    #[test]
    fn evolved_example_hundred_bursts() {
        assert_eq!(infections_after_evolved(EXAMPLE, 100), Some(26));
    }

    /// Statement: "of the first 10000000 bursts, 2511944 will result in
    /// infection." Decisive Part-Two anchor; heavy, so #[ignore]-gated and
    /// run explicitly with `cargo test --release -- --ignored`.
    #[test]
    #[ignore]
    fn evolved_example_ten_million_bursts() {
        assert_eq!(infections_after_evolved(EXAMPLE, 10_000_000), Some(2_511_944));
    }

    /// Part-Two anchor over the served map (measured via the release binary).
    const PART_TWO_ANSWER: usize = 2_512_017;
    #[test]
    #[ignore]
    fn real_input_part_two() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_two(&txt), Some(PART_TWO_ANSWER));
    }
}