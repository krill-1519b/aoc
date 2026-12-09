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

/// Parsed pipe map: program id -> the ids it lists as direct pipes.
/// Peers are kept as-listed (self-pipes and repeated ids are tolerated in
/// a line); cross-line consistency is enforced at parse time.
#[derive(Debug, PartialEq)]
pub struct Village {
    pub adj: HashMap<u32, Vec<u32>>,
}

impl Village {
    /// Connected component containing `start` (iterative DFS). Returns
    /// None when the program does not exist.
    fn component(&self, start: u32) -> Option<HashSet<u32>> {
        let mut seen: HashSet<u32> = HashSet::new();
        let mut stack = vec![start];
        while let Some(v) = stack.pop() {
            if !seen.insert(v) {
                continue;
            }
            match self.adj.get(&v) {
                Some(ps) => stack.extend(ps.iter().copied()),
                None => return None, // referenced an undeclared program
            }
        }
        Some(seen)
    }

    /// How many connected components the whole village splits into.
    fn count_groups(&self) -> usize {
        let mut seen: HashSet<u32> = HashSet::new();
        let mut groups = 0;
        for &root in self.adj.keys() {
            if !seen.contains(&root) {
                groups += 1;
                if let Some(comp) = self.component(root) {
                    seen.extend(comp);
                } else {
                    return 0; // unreachable: parse guarantees closure
                }
            }
        }
        groups
    }
}

/// Parse the door-to-door list. Line shape: `N <-> a, b, c` where N and
/// every peer are (possibly multi-digit) unsigned integers and framing
/// whitespace is allowed everywhere. Rejected: empty input, interior blank
/// lines, a missing `<->`, empty program/peer fields, non-digit tokens,
/// ids above u32, two lines declaring the same program, and any peer that
/// no line declares (the recorded list must close over itself).
pub fn parse_village(input: &str) -> Option<Village> {
    let all: Vec<&str> = input.lines().collect();
    // Blank lines may frame the block but not sit inside it.
    let first = all.iter().position(|l| !l.trim().is_empty())?;
    let last = all.iter().rposition(|l| !l.trim().is_empty()).unwrap();
    for l in &all[first..=last] {
        if l.trim().is_empty() {
            return None;
        }
    }
    let mut adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in &all[first..=last] {
        let (left, right) = line.split_once("<->")?;
        let n: u32 = left.trim().parse().ok()?;
        if !left.trim().chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if right.trim().is_empty() {
            return None;
        }
        let mut peers = Vec::new();
        for tok in right.split(',') {
            let t = tok.trim();
            if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            peers.push(t.parse().ok()?);
        }
        if adj.insert(n, peers).is_some() {
            return None; // double declaration of one program
        }
    }
    // Closure: every listed peer must itself have a line.
    for (_, ps) in &adj {
        for p in ps {
            if !adj.contains_key(p) {
                return None;
            }
        }
    }
    Some(Village { adj })
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(parse_village(input)?.component(0)?.len())
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(parse_village(input)?.count_groups())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement example, verbatim from the live page (code span decoded):
    /// In this example, the following programs are in the group that
    /// contains program ID 0: 0 by definition; 2 directly connected to 0;
    /// 3 via program 2; 4 via program 2; 5 via programs 6, then 4, then 2;
    /// 6 via programs 4, then 2. "a total of 6 programs … all but program
    /// 1, which has a pipe that connects it to itself."
    const EXAMPLE: &str = "\
0 <-> 2
1 <-> 1
2 <-> 0, 3, 4
3 <-> 2, 4
4 <-> 2, 3, 6
5 <-> 6
6 <-> 4, 5";

    #[test]
    fn statement_group_of_zero() {
        let v = parse_village(EXAMPLE).unwrap();
        let comp = v.component(0).unwrap();
        assert_eq!(comp.len(), 6);
        assert_eq!(
            comp,
            [0u32, 2, 3, 4, 5, 6].into_iter().collect::<HashSet<_>>()
        );
        // Program 1 sits alone behind its self-pipe.
        let solo = v.component(1).unwrap();
        assert_eq!(solo, [1u32].into_iter().collect());
        assert_eq!(part_one(EXAMPLE), Some(6));
    }

    /// "these pipes are bidirectional; if 8 says it can communicate with
    /// 11, then 11 will say it can communicate with 8" — the recording
    /// lists both sides of every pipe.
    #[test]
    fn bidirectional_pipes_recorded_on_both_sides() {
        let v = parse_village("8 <-> 11\n11 <-> 8").unwrap();
        assert_eq!(v.component(8).unwrap(), v.component(11).unwrap());
        assert_eq!(part_one("11 <-> 8\n8 <-> 11"), None); // no program 0
        assert_eq!(part_two("11 <-> 8\n8 <-> 11"), Some(1));
    }

    /// A lone self-pipe forms its own one-program group (the "program 1"
    /// case from the statement bullets).
    #[test]
    fn self_pipe_is_its_own_group() {
        assert_eq!(part_two("3 <-> 3"), Some(1));
        assert_eq!(part_two("3 <-> 3\n4 <-> 4, 5\n5 <-> 4"), Some(2));
        // Repeated self entries in a line are inert.
        assert_eq!(part_two("3 <-> 3, 3"), Some(1));
    }

    #[test]
    fn parser_rejects_bad_inputs() {
        for bad in [
            "",
            "   \t\n",
            "0<->",          // empty peer list
            "<-> 2",         // missing program id
            "0 -> 2",        // not the pipe marker
            "0 <-> 2 <-> 3", // garbage after first peer
            "0 <-> ,",       // empty token
            "0 <-> 2,,3",    // doubled comma
            "0 <-> 2 x",     // stray characters
            "-1 <-> 2",      // signed id
            "0 <-> -2",      // signed peer
            "a <-> 1",       // non-numeric program
            "99999999999999999999 <-> 1", // overflow
            "0 <-> 2\n0 <-> 3", // two lines for one program
            "0 <-> 2",       // peer 2 has no line of its own
            "3 <->\n",       // unterminated line
        ] {
            assert_eq!(parse_village(bad), None, "should reject {bad:?}");
            assert_eq!(part_one(bad), None, "part_one should reject {bad:?}");
            assert_eq!(part_two(bad), None, "part_two should reject {bad:?}");
        }
        // Framing whitespace is fine; peers may arrive in any order.
        assert_eq!(
            parse_village("\n 0 <->  2 , 1 \n 1 <-> 0\t\n 2 <-> 0 ")
                .unwrap()
                .adj
                .get(&0),
            Some(&vec![2u32, 1])
        );
        // Blank lines may frame but not split the block.
        assert_eq!(part_two("0 <-> 0"), Some(1));
        assert_eq!(parse_village("0 <-> 0\n\n1 <-> 1"), None);
        assert_eq!(parse_village("\n0 <-> 0\n"), Some(parse_village("0 <-> 0").unwrap()));
        // Program 0 entirely absent: part one is undefined, part two not.
        let v = "7 <-> 8\n8 <-> 7";
        assert_eq!(part_one(v), None);
        assert_eq!(part_two(v), Some(1));
        // Several well-separated groups.
        assert_eq!(
            part_two("0 <-> 1\n1 <-> 0\n2 <-> 2\n3 <-> 4\n4 <-> 3"),
            Some(3)
        );
    }

    /// Real served input, pinned against the same bytes: 35543 raw bytes
    /// with a single trailing newline; 2000 lines naming exactly the ids
    /// 0..=1999 once each. Answers cross-checked against an independent
    /// Node implementation over the same bytes (which also reproduces the
    /// statement example's six-program group).
    #[test]
    fn real_input_shape_and_answers() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 35543);
        assert!(txt.ends_with('\n'));
        let v = parse_village(&txt).unwrap();
        assert_eq!(v.adj.len(), 2000);
        let declared: HashSet<u32> = v.adj.keys().copied().collect();
        assert_eq!(*declared.iter().max().unwrap(), 1999);
        assert_eq!(*declared.iter().min().unwrap(), 0);
        for i in 0..=1999u32 {
            assert!(declared.contains(&i), "missing program {i}");
        }
        assert_eq!(
            v.adj.get(&0),
            Some(&vec![412u32, 480, 777, 1453]),
            "first line"
        );
        assert_eq!(v.adj.get(&1999), Some(&vec![1162u32]), "last line");
        let total_deg: usize = v.adj.values().map(|ps| ps.len()).sum();
        assert_eq!(total_deg, 3794);
        let self_loops = v
            .adj
            .iter()
            .filter(|(id, ps)| ps.contains(id))
            .count();
        assert_eq!(self_loops, 206);
        assert_eq!(part_one(&txt), Some(145));
        assert_eq!(part_two(&txt), Some(207));
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!(
                "Part A (programs in the group that contains program ID 0) : {}",
                a
            );
            println!(
                "Part B (total number of groups) : {}",
                b
            );
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}