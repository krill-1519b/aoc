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

/// A magnetic component: two port types and its strength contribution
/// (the sum of the two ports, counted once per component in a bridge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Comp {
    a: u16,
    b: u16,
    w: u16, // a + b
}

/// Parse the inventory: one `A/B` per line. Framing blank lines are dropped;
/// any malformed line (wrong arity, non-numeric, negative, out of range) or
/// an empty listing yields `None`.
fn parse(input: &str) -> Option<Vec<Comp>> {
    let mut comps = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue; // framing blanks tolerated everywhere
        }
        let toks: Vec<&str> = line.split(['/']).collect();
        if toks.len() != 2 {
            return None;
        }
        let num = |t: &str| -> Option<u16> {
            if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            t.parse::<u16>().ok()
        };
        let a = num(toks[0])?;
        let b = num(toks[1])?;
        comps.push(Comp {
            a,
            b,
            w: a + b,
        });
    }
    if comps.is_empty() {
        return None;
    }
    Some(comps)
}

/// Bucket component indices by each port they offer (self-loops listed once).
fn buckets(comps: &[Comp]) -> Vec<Vec<usize>> {
    let max_port = comps.iter().map(|c| c.a.max(c.b)).max().unwrap_or(0);
    let mut by_port: Vec<Vec<usize>> = vec![Vec::new(); max_port as usize + 1];
    for (i, c) in comps.iter().enumerate() {
        by_port[c.a as usize].push(i);
        if c.b != c.a {
            by_port[c.b as usize].push(i);
        }
    }
    by_port
}

/// Part One objective: a bridge's strength alone. Solved by memoized DFS over
/// (current free port, bitmask of used components); the future depends only
/// on those two, so repeated states collapse. Returns the maximum strength of
/// any trail starting at a zero-pin port, or `None` for an empty inventory.
fn strongest_bridge(comps: &[Comp]) -> Option<i64> {
    if comps.is_empty() {
        return None;
    }
    let by_port = buckets(comps);
    let mut memo: HashMap<(u64, u16), i64> = HashMap::new();
    dfs_strength(comps, &by_port, &mut memo, 0, 0)
}

fn dfs_strength(
    comps: &[Comp],
    by_port: &Vec<Vec<usize>>,
    memo: &mut HashMap<(u64, u16), i64>,
    port: u16,
    mask: u64,
) -> Option<i64> {
    if let Some(&v) = memo.get(&(mask, port)) {
        return Some(v);
    }
    let mut best: i64 = 0; // stopping here adds nothing
    for &ci in &by_port[port as usize] {
        let bit = 1u64 << ci;
        if mask & bit != 0 {
            continue;
        }
        let c = comps[ci];
        let next = if c.a == port { c.b } else { c.a };
        if let Some(sub) = dfs_strength(comps, by_port, memo, next, mask | bit) {
            let val = c.w as i64 + sub;
            if val > best {
                best = val;
            }
        }
    }
    memo.insert((mask, port), best);
    Some(best)
}

/// Part Two objective: a (component count, strength) pair, compared
/// lexicographically — MORE COMPONENTS FIRST, strength only breaks ties.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pair {
    cnt: i64,
    strength: i64,
}

impl Pair {
    fn beats(self, other: Pair) -> bool {
        (self.cnt, self.strength) > (other.cnt, other.strength)
    }
}

/// Longest-then-strongest bridge. Same state/memoization as Part One, but
/// carries the pair and keeps the lexicographically best continuation. Since
/// adding a fixed prefix shifts every candidate's count/strength by the same
/// amounts, the lex order is preserved and optimal substructure holds.
fn longest_strongest_bridge(comps: &[Comp]) -> Option<Pair> {
    if comps.is_empty() {
        return None;
    }
    let by_port = buckets(comps);
    let mut memo: HashMap<(u64, u16), Pair> = HashMap::new();
    dfs_pair(comps, &by_port, &mut memo, 0, 0)
}

fn dfs_pair(
    comps: &[Comp],
    by_port: &Vec<Vec<usize>>,
    memo: &mut HashMap<(u64, u16), Pair>,
    port: u16,
    mask: u64,
) -> Option<Pair> {
    if let Some(&v) = memo.get(&(mask, port)) {
        return Some(v);
    }
    let mut best = Pair { cnt: 0, strength: 0 };
    for &ci in &by_port[port as usize] {
        let bit = 1u64 << ci;
        if mask & bit != 0 {
            continue;
        }
        let c = comps[ci];
        let next = if c.a == port { c.b } else { c.a };
        if let Some(sub) = dfs_pair(comps, by_port, memo, next, mask | bit) {
            let cand = Pair {
                cnt: sub.cnt + 1,
                strength: sub.strength + c.w as i64,
            };
            if cand.beats(best) {
                best = cand;
            }
        }
    }
    memo.insert((mask, port), best);
    Some(best)
}

/// Part One: the strength of the strongest bridge buildable from the served
/// inventory (bridge must begin at a zero-pin port).
pub fn part_one(input: &str) -> Option<i64> {
    let comps = parse(input)?;
    strongest_bridge(&comps)
}

/// Part Two: the strength of the LONGEST bridge; ties broken by strength.
pub fn part_two(input: &str) -> Option<i64> {
    let comps = parse(input)?;
    longest_strongest_bridge(&comps).map(|p| p.strength)
}

fn main() {
    let txt = load_input();
    match part_one(&txt) {
        Some(n) => println!("Part A (strongest bridge strength) : {n}"),
        None => eprintln!("Part A: could not parse the inventory"),
    }
    match part_two(&txt) {
        Some(n) => println!("Part B (strength of the longest bridge) : {n}"),
        None => eprintln!("Part B: could not parse the inventory"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement's example inventory.
    const EXAMPLE: &str = "0/2\n2/2\n2/3\n3/4\n3/5\n0/1\n10/1\n9/10\n";

    /// Part One example: strongest bridge 0/1 -- 10/1 -- 9/10 = 31.
    #[test]
    fn example_strongest_is_31() {
        assert_eq!(part_one(EXAMPLE), Some(31));
    }

    /// Part Two example: the longest bridges use 4 components; the stronger
    /// of the two (using 3/5) has strength 0+2 + 2+2 + 2+3 + 3+5 = 19.
    #[test]
    fn example_longest_strongest_is_19() {
        assert_eq!(part_two(EXAMPLE), Some(19));
        // and the pair itself: 4 components, strength 19
        let comps = parse(EXAMPLE).unwrap();
        assert_eq!(
            longest_strongest_bridge(&comps),
            Some(Pair { cnt: 4, strength: 19 })
        );
    }

    /// Single component: length 1, strength N.
    #[test]
    fn single_component() {
        assert_eq!(part_one("0/7\n"), Some(7));
        assert_eq!(part_two("0/7\n"), Some(7));
    }

    /// Part Two must prefer LENGTH over raw strength: here the 2-component
    /// high-strength branch (0/5 -- 5/6, strength 16) loses to a longer
    /// 3-component weak chain (0/1 -- 1/1 -- 1/2, strength 1+2+3 = 6).
    #[test]
    fn part_two_prefers_length_over_strength() {
        let inv = "0/5\n5/6\n0/1\n1/1\n1/2\n";
        let comps = parse(inv).unwrap();
        // Part One ignores length and would pick the strength-16 branch.
        assert_eq!(strongest_bridge(&comps), Some(16));
        // Part Two takes the 3-component chain despite its lower strength.
        let p = longest_strongest_bridge(&comps).unwrap();
        assert_eq!(p.cnt, 3);
        assert_eq!(p.strength, 6); // 0/1(1) + 1/1(2) + 1/2(3)
        assert_eq!(part_two(inv), Some(6));
    }

    /// Parser rejections: bad arity, non-numeric, signs, empty.
    #[test]
    fn parser_rejects_bad_inventory() {
        for bad in ["", "\n\n", "0", "0/", "/3", "a/b", "0/-3", "0/3/4", "0/x"] {
            assert_eq!(parse(bad), None, "should reject {bad:?}");
        }
        assert!(parse("\n0/2\n2/2\n\n").is_some());
    }

    /// Order within a component does not matter: 9/10 == 10/9 for bridging.
    #[test]
    fn component_order_irrelevant() {
        assert_eq!(
            part_one("0/1\n1/10\n10/9\n"),
            part_one("0/1\n1/10\n9/10\n")
        );
    }

    /// Served inventory shape: 57 components, 323 bytes.
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 323, "exact byte length");
        let comps = parse(&txt).expect("served inventory parses");
        assert_eq!(comps.len(), 57, "57 components");
    }

    /// Part-One anchor over the served inventory (cross-checked against an
    /// independent BigInt-bitmask DFS in Node).
    #[test]
    fn real_input_part_one() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_one(&txt), Some(2006)); // measured; server-verified
    }

    /// Part-Two anchor: the longest bridge uses 34 components with strength
    /// 1994 (weaker than the Part-One maximum, as the puzzle intends).
    #[test]
    fn real_input_part_two() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_two(&txt), Some(1994)); // measured; server-verified
    }
}