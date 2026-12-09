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

/// One parsed program line: its name, its own disc weight, and the names of
/// the programs directly above it on its disc (empty for tops of towers).
#[derive(Debug)]
struct Program {
    name: String,
    weight: u32,
    children: Vec<String>,
}

/// Parse the raw tower list. Each non-blank line must be exactly
/// `name (weight)` or `name (weight) -> a, b, ...`: a word name, digits-only
/// weight inside parentheses, and comma-separated word child names after an
/// optional arrow. Rejects blank/missing weights, non-numeric weights,
/// garbage tokens, duplicate definitions, and children that are never
/// defined anywhere.
fn parse_programs(input: &str) -> Option<Vec<Program>> {
    let mut out: Vec<Program> = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (head, rest) = match line.find("->") {
            Some(i) => (&line[..i], Some(line[i + 2..].trim())),
            None => (line, None),
        };
        let (open, close) = (head.find('(')?, head.find(')')?);
        if open == 0 || close < open + 2 {
            return None;
        }
        let name = head[..open].trim();
        let weight = head[open + 1..close].trim();
        if !valid_name(name) || !valid_weight(weight) {
            return None;
        }
        // Nothing but whitespace may separate the parts of the head.
        if head.replace([' ', '\t'], "").len() != name.len() + weight.len() + 2 {
            return None;
        }
        let children: Vec<String> = match rest {
            Some(r) => r.split(',').map(str::trim).map(str::to_string).collect(),
            None => Vec::new(),
        };
        if children.iter().any(|c| !valid_name(c)) {
            return None;
        }
        out.push(Program {
            name: name.to_string(),
            weight: weight.parse().ok()?,
            children,
        });
    }
    if out.is_empty() {
        return None;
    }
    let defined: HashSet<&str> = out.iter().map(|p| p.name.as_str()).collect();
    if defined.len() != out.len() {
        return None; // duplicate program definition
    }
    for p in &out {
        for c in &p.children {
            if !defined.contains(c.as_str()) {
                return None;
            }
        }
    }
    Some(out)
}

fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn valid_weight(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// The parsed tower with fast name lookup.
struct Tower {
    progs: Vec<Program>,
    idx: HashMap<String, usize>,
}

impl Tower {
    fn new(input: &str) -> Option<Tower> {
        let progs = parse_programs(input)?;
        let idx = progs
            .iter()
            .enumerate()
            .map(|(i, p)| (p.name.clone(), i))
            .collect();
        let t = Tower { progs, idx };
        t.bottom()?; // requires one root and a full acyclic hang-off
        Some(t)
    }

    /// Index of the single program supporting the whole tower — the one
    /// never named as another program's child. Returns `None` unless exactly
    /// one such program exists AND the remaining lines form one acyclic
    /// tree hanging off it (every program reachable from it, none with two
    /// parents, no cycles including self-loops).
    fn bottom(&self) -> Option<usize> {
        let referenced: HashSet<&str> = self
            .progs
            .iter()
            .flat_map(|p| p.children.iter())
            .map(String::as_str)
            .collect();
        let candidates: Vec<usize> = (0..self.progs.len())
            .filter(|&i| !referenced.contains(self.progs[i].name.as_str()))
            .collect();
        if candidates.len() != 1 {
            return None;
        }
        let root = candidates[0];
        // Iterative post-order DFS with three-state coloring: hitting an
        // on-stack node is a cycle; a second visit of a finished node means
        // two parents (also impossible in a tower).
        let mut color = vec![0u8; self.progs.len()];
        let mut count = 0usize;
        let mut stack: Vec<(usize, usize)> = vec![(root, 0)];
        color[root] = 1;
        while let Some((i, k)) = stack.pop() {
            if k < self.progs[i].children.len() {
                let ci = self.idx[&self.progs[i].children[k]];
                if color[ci] == 0 {
                    color[ci] = 1;
                    stack.push((i, k + 1));
                    stack.push((ci, 0));
                } else {
                    return None;
                }
            } else {
                color[i] = 2;
                count += 1;
            }
        }
        (count == self.progs.len()).then_some(root)
    }

    /// Total tower weight at `i`: its own weight plus every program above it,
    /// recursively ("the sum of the weights of the programs in that tower").
    fn total(&self, i: usize) -> u64 {
        let acc = self.progs[i].weight as u64;
        self.progs[i]
            .children
            .iter()
            .fold(acc, |s, c| s + self.total(self.idx[c]))
    }

    /// The weight the one wrong-weighted program would need. Descends from
    /// the root: at each disc, the stack totals of a strict majority of
    /// children agree, and the lone outlier carries the mistake down. When a
    /// node's children all agree, the node's own weight is the mistake and
    /// `expected` (the total its parent's disc requires from it) fixes it;
    /// at a leaf the entire stack is itself, so the corrected weight is
    /// simply `expected`. Ties and multi-outlier discs admit no unique
    /// culprit and yield `None`.
    fn corrected_weight(&self, i: usize, expected: Option<u64>) -> Option<u64> {
        let kids: Vec<usize> = self.progs[i]
            .children
            .iter()
            .map(|c| self.idx[c])
            .collect();
        if kids.is_empty() {
            // Leaf: stack total == own weight, so the fixed weight is the
            // total its parent needs from it.
            return expected;
        }
        let mut by_total: HashMap<u64, Vec<usize>> = HashMap::new();
        for &k in &kids {
            by_total.entry(self.total(k)).or_default().push(k);
        }
        match by_total.len() {
            1 => {
                // Children agree: this node's own weight is wrong.
                let e = expected?;
                Some(e.checked_add(self.progs[i].weight as u64)?.checked_sub(self.total(i))?)
            }
            2 => {
                // Exactly one child may deviate, and the rest must agree —
                // a 1-vs-1 split on a two-child disc is undecidable.
                let entries: Vec<(u64, Vec<usize>)> = by_total.into_iter().collect();
                // The larger group sets the agreed total; the smaller one
                // must contain exactly the single deviating child.
                let (i_ok, i_odd) = if entries[0].1.len() > entries[1].1.len() {
                    (0usize, 1usize)
                } else {
                    (1usize, 0usize)
                };
                if entries[i_ok].1.len() < 2 || entries[i_odd].1.len() != 1 {
                    return None;
                }
                self.corrected_weight(entries[i_odd].1[0], Some(entries[i_ok].0))
            }
            _ => None,
        }
    }
}

/// Name of the single program supporting the whole tower.
pub fn bottom_program(input: &str) -> Option<String> {
    let t = Tower::new(input)?;
    let i = t.bottom()?;
    Some(t.progs[i].name.clone())
}

/// The weight the one wrong-weighted program would need to balance the
/// whole tower (`None` when the input is unparseable or admits no unique
/// culprit).
pub fn corrected_weight(input: &str) -> Option<u64> {
    let t = Tower::new(input)?;
    let i = t.bottom()?;
    t.corrected_weight(i, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement example, pinned verbatim from the live puzzle page:
    /// ```text
    /// pbga (66)
    /// xhth (57)
    /// ebii (61)
    /// havc (66)
    /// ktlj (57)
    /// fwft (72) -> ktlj, cntj, xhth
    /// qoyq (66)
    /// padx (45) -> pbga, havc, qoyq
    /// tknk (41) -> ugml, padx, fwft
    /// jptl (61)
    /// ugml (68) -> gyxo, ebii, jptl
    /// gyxo (61)
    /// cntj (57)
    /// ```
    /// "In this example, tknk is at the bottom of the tower (the bottom
    /// program)".
    const EXAMPLE: &str = "pbga (66)\nxhth (57)\nebii (61)\nhavc (66)\nktlj (57)\nfwft (72) -> ktlj, cntj, xhth\nqoyq (66)\npadx (45) -> pbga, havc, qoyq\ntknk (41) -> ugml, padx, fwft\njptl (61)\nugml (68) -> gyxo, ebii, jptl\ngyxo (61)\ncntj (57)\n";

    #[test]
    fn statement_example_bottom_is_tknk() {
        assert_eq!(bottom_program(EXAMPLE), Some("tknk".to_string()));
    }

    #[test]
    fn statement_example_corrected_weight_is_60() {
        // "ugml's stack is heavier than the other two … ugml itself is too
        // heavy: it needs to be 8 units lighter for its stack to weigh 243
        // and keep the towers balanced. If this change were made, its
        // weight would be 60."
        assert_eq!(corrected_weight(EXAMPLE), Some(60));
    }

    #[test]
    fn statement_example_stack_sums() {
        // Pins the statement's printed arithmetic for tknk's disc:
        //   ugml + (gyxo + ebii + jptl) = 68 + (61 + 61 + 61) = 251
        //   padx + (pbga + havc + qoyq) = 45 + (66 + 66 + 66) = 243
        //   fwft + (ktlj + cntj + xhth) = 72 + (57 + 57 + 57) = 243
        let t = Tower::new(EXAMPLE).expect("statement example parses");
        assert_eq!(t.total(t.idx["ugml"]), 251);
        assert_eq!(t.total(t.idx["padx"]), 243);
        assert_eq!(t.total(t.idx["fwft"]), 243);
        // Per the statement, gyxo/ebii/jptl "must all have the same weight,
        // and they do: 61".
        for leaf in ["gyxo", "ebii", "jptl"] {
            assert_eq!(t.total(t.idx[leaf]), 61);
        }
        // "The weight of a tower is the sum of the weights of the programs
        // in that tower": the full tower sums everything once.
        assert_eq!(t.total(t.idx["tknk"]), 41 + 251 + 243 + 243);
    }

    #[test]
    fn parses_statement_example_structure() {
        let t = Tower::new(EXAMPLE).expect("statement example parses");
        assert_eq!(t.progs.len(), 13);
        let fwft = &t.progs[t.idx["fwft"]];
        assert_eq!(fwft.weight, 72);
        assert_eq!(fwft.children, vec!["ktlj", "cntj", "xhth"]);
        let tknk = &t.progs[t.idx["tknk"]];
        assert_eq!(tknk.weight, 41);
        assert_eq!(tknk.children, vec!["ugml", "padx", "fwft"]);
        // Leaves hold no disc: empty child lists, not missing entries.
        for leaf in ["pbga", "gyxo"] {
            assert!(t.progs[t.idx[leaf]].children.is_empty());
        }
    }

    #[test]
    fn misplaced_leaf_and_misplaced_internal_node() {
        // One leaf off by one unit among three siblings.
        assert_eq!(
            corrected_weight("a (5) -> b, c, d\nb (9)\nc (9)\nd (8)\n"),
            Some(9)
        );
        // The middle node's own weight wrong, its children in agreement:
        // a's disc sees m=9 against x=y=5, so m's stack must weigh 5 and
        // m's own weight becomes 7 + (5 - 9) = 3.
        assert_eq!(
            corrected_weight("a (1) -> m, x, y\nm (7) -> p, q\np (1)\nx (5)\ny (5)\nq (1)\n"),
            Some(3)
        );
    }

    #[test]
    fn degenerate_and_ambiguous_cases() {
        // Single program: holds no disc, nothing to rebalance.
        assert_eq!(bottom_program("solo (1)\n"), Some("solo".to_string()));
        assert_eq!(corrected_weight("solo (1)\n"), None);
        // Fully balanced tower: no culprit exists.
        assert_eq!(corrected_weight("a (1) -> b, c, d\nb (2)\nc (2)\nd (2)\n"), None);
        // Two roots: no single bottom program.
        assert_eq!(bottom_program("a (1)\nb (2)\n"), None);
        assert_eq!(corrected_weight("a (1) -> b, c\nb (9)\nc (8)\nd (7)\n"), None);
        // Two outliers on one disc: no unique culprit.
        assert_eq!(
            corrected_weight("a (1) -> b, c, d, e\nb (9)\nc (9)\nd (8)\ne (8)\n"),
            None
        );
        // 1-vs-1 split on a two-child disc: undecidable.
        assert_eq!(corrected_weight("a (1) -> b, c\nb (9)\nc (8)\n"), None);
        // Cycles and double-parented programs are not towers.
        assert_eq!(bottom_program("a (1) -> b\nb (1) -> a\n"), None);
        assert_eq!(bottom_program("a (1) -> b\nb (1) -> c\nc (1) -> b\n"), None);
        assert_eq!(bottom_program("a (1) -> b\nb (1)\nb2 (1) -> b\n"), None);
        assert_eq!(bottom_program("a (1) -> a\n"), None); // self-loop
    }

    #[test]
    fn parser_rejects_bad_lines() {
        assert_eq!(bottom_program(""), None);
        assert_eq!(bottom_program("   \n\t\n"), None);
        assert_eq!(bottom_program("a ()\n"), None); // missing weight
        assert_eq!(bottom_program("a (-5)\n"), None); // negative weight
        assert_eq!(bottom_program("a (5x)\n"), None); // non-numeric weight
        assert_eq!(bottom_program("(5)\n"), None); // missing name
        assert_eq!(bottom_program("a (5) junk\n"), None); // garbage tail
        assert_eq!(bottom_program("a (5) -> ,\n"), None); // empty child token
        assert_eq!(bottom_program("a (5) -> b\nc (1)\n"), None); // undefined child
        assert_eq!(bottom_program("a (5)\na (9)\n"), None); // duplicate definition
        assert_eq!(bottom_program("a (99999999999999999999)\n"), None); // weight overflow
    }

    // Real served input: 1178 programs, 1177 of them named as someone's
    // child, so a unique bottom exists. Both answers cross-checked against
    // an independent Node implementation over the same bytes (whose traced
    // descent also ends at ncrxh: 1679 -> 1674).
    #[test]
    fn real_input_shape() {
        let input = load_input();
        let lines = input.lines().filter(|l| !l.trim().is_empty()).count();
        assert_eq!(lines, 1178);
        assert_eq!(bottom_program(&input), Some("vmpywg".to_string()));
        assert_eq!(corrected_weight(&input), Some(1674));
    }
}

fn main() {
    let input = load_input();
    match (bottom_program(&input), corrected_weight(&input)) {
        (Some(a), Some(b)) => {
            println!("Part A (bottom program name) : {}", a);
            println!("Part B (corrected weight of the wrong program) : {}", b);
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}