//! AoC 2015 Day 9 — "All in a Single Night"
//!
//! Santa visits N locations exactly once; he may start and end anywhere.
//! Distances form a symmetric complete graph given as `A to B = d` lines.
//!
//! Part A: minimum total distance over all Hamiltonian paths.
//! Part B: maximum total distance over all Hamiltonian paths.
//!
//! N <= 7 here, so plain enumeration of every permutation (at most 7!) is
//! cheaper than any fancier DP and easier to audit.

/// Parsed symmetric distance table over named locations.
struct Graph {
    names: Vec<String>,
    dist: Vec<Vec<u64>>,
}

impl Graph {
    fn new(names: &[String]) -> Self {
        let n = names.len();
        Self {
            names: names.to_vec(),
            dist: vec![vec![0; n]; n],
        }
    }

    fn idx(&self, name: &str) -> usize {
        self.names
            .iter()
            .position(|n| n == name)
            .unwrap_or_else(|| panic!("unknown location: {name}"))
    }

    fn connect(&mut self, a: &str, b: &str, d: u64) {
        let (i, j) = (self.idx(a), self.idx(b));
        assert_eq!(self.dist[i][j], 0, "edge {a}-{b} set twice");
        self.dist[i][j] = d;
        self.dist[j][i] = d;
    }

    /// Total distance of one order visiting every node exactly once.
    fn route_cost(&self, order: &[usize]) -> u64 {
        order.windows(2).map(|w| self.dist[w[0]][w[1]]).sum()
    }
}

/// Parse `A to B = d` lines into a symmetric table.
fn parse(input: &str) -> Graph {
    // First pass: collect place names (each line names two known places),
    // second pass: fill the table. Two passes keep borrows simple.
    let edges: Vec<(String, String, u64)> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let Some((route, dist)) = line.split_once(" = ") else {
                panic!("bad line: {line:?}");
            };
            let d: u64 = dist.parse().expect("bad distance in {line:?}");
            let Some((a, b)) = route.split_once(" to ") else {
                panic!("bad line: {line:?}");
            };
            (a.to_string(), b.to_string(), d)
        })
        .collect();

    let mut names: Vec<String> = Vec::new();
    for (a, b, _) in &edges {
        if !names.contains(a) {
            names.push(a.clone());
        }
        if !names.contains(b) {
            names.push(b.clone());
        }
    }

    let mut g = Graph::new(&names);
    for (a, b, d) in &edges {
        g.connect(a, b, *d);
    }
    g
}

/// In-place next lexicographic permutation; returns false after the last one.
fn next_permutation(v: &mut [usize]) -> bool {
    let n = v.len();
    if n <= 1 {
        return false;
    }
    // Largest index i with v[i - 1] < v[i]; none means already descending.
    let mut i = n - 1;
    while i > 0 && v[i - 1] >= v[i] {
        i -= 1;
    }
    if i == 0 && v[0] >= v[1] {
        return false;
    }
    // Swap pivot v[i-1] with the rightmost element larger than it, then
    // reverse the suffix.
    let mut j = n - 1;
    while v[j] <= v[i - 1] {
        j -= 1;
    }
    v.swap(i - 1, j);
    v[i..].reverse();
    true
}

/// Min/max total distance across every permutation of the locations
/// (all Hamiltonian paths; start/end are free, so no fixing needed).
fn min_max(input: &str) -> (u64, u64) {
    let g = parse(input);
    let n = g.names.len();
    let mut idxs: Vec<usize> = (0..n).collect();
    let mut lo = u64::MAX;
    let mut hi = 0;
    loop {
        let cost = g.route_cost(&idxs);
        lo = lo.min(cost);
        hi = hi.max(cost);
        if !next_permutation(&mut idxs) {
            break;
        }
    }
    (lo, hi)
}

// --- public entry points -------------------------------------------------

/// Part A: shortest route through every location exactly once.
pub fn shortest(input: &str) -> u64 {
    min_max(input).0
}

/// Part B: longest route through every location exactly once.
pub fn longest(input: &str) -> u64 {
    min_max(input).1
}

fn read_input() -> String {
    std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir")
}

fn main() {
    let input = read_input();
    println!("Part A (shortest route): {}", shortest(&input));
    println!("Part B (longest route): {}", longest(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "London to Dublin = 464\nLondon to Belfast = 518\nDublin to Belfast = 141\n";

    #[test]
    fn statement_routes_enumerated() {
        // The live statement lists all six routes explicitly:
        //   Dublin -> London -> Belfast = 982
        //   London -> Dublin -> Belfast = 605
        //   London -> Belfast -> Dublin = 659
        //   Dublin -> Belfast -> London = 659
        //   Belfast -> Dublin -> London = 605
        //   Belfast -> London -> Dublin = 982
        let g = parse(EXAMPLE);
        let mut costs: Vec<u64> = perm_costs(&g);
        costs.sort_unstable();
        assert_eq!(costs, vec![605, 605, 659, 659, 982, 982]);
    }

    #[test]
    fn statement_shortest_is_605() {
        // "...the answer is 605 in this example."
        assert_eq!(shortest(EXAMPLE), 605);
    }

    #[test]
    fn statement_longest_is_982() {
        // Max of the six enumerated routes above.
        assert_eq!(longest(EXAMPLE), 982);
    }

    fn perm_costs(g: &Graph) -> Vec<u64> {
        let mut idxs = (0..g.names.len()).collect::<Vec<_>>();
        let mut out = Vec::new();
        loop {
            out.push(g.route_cost(&idxs));
            if !next_permutation(&mut idxs) {
                break;
            }
        }
        out
    }
}