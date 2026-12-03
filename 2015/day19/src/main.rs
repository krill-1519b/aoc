//! Day 19: Medicine for Rudolph.
//!
//! The fusion plant starts from a molecule and applies one replacement per
//! step. Part One counts how many *distinct* molecules a single replacement
//! can produce; Part Two finds the fewest steps from the single electron
//! `e` to the medicine.
//!
//! Because every rule's left-hand side is a single atom, expanding one atom
//! never reaches across region boundaries: a forward build is exactly a
//! parse tree of the medicine under this context-free grammar, where one
//! production application is one internal node. The fewest-step build is
//! therefore the minimum-cost parse, computed by interval DP:
//!
//! `cost(a, i, j)` = min steps for atom `a` to derive exactly `w[i..j)`,
//! base case `cost(a, i, i+1) == 0` when `w[i] == a` (the atom is simply
//! never expanded), and each production `a -> r1 .. rk` contributes
//! `1 + min over splits i < s1 < .. < s_{k-1} < j of
//! sum cost(r_p, s_{p-1}, s_p)` (every part derives at least one atom).
//! Production layers are combined as repeated min-plus convolutions, so the
//! main pass costs roughly O(sum_of_arities x n^3/6) ~ 6e8 elementary
//! operations for the live input (n = 274 atoms, 43 rules).

use std::collections::HashSet;
use std::env;
use std::fs;

#[derive(Debug)]
struct Rule {
    lhs: String,
    rhs: String,
}

/// Split the raw text into the replacement rules and the starting molecule
/// (the final non-empty line after the rules).
fn parse_input(input: &str) -> Result<(Vec<Rule>, String), String> {
    let mut rules = Vec::new();
    let mut start = None;
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match trimmed.split_once("=>") {
            Some((lhs, rhs)) => rules.push(Rule {
                lhs: lhs.trim().to_string(),
                rhs: rhs.trim().to_string(),
            }),
            None => start = Some(trimmed.to_string()),
        }
    }
    let start = start.ok_or_else(|| "no starting molecule found".to_string())?;
    if rules.is_empty() {
        return Err("no replacement rules found".to_string());
    }
    Ok((rules, start))
}

/// Every distinct molecule reachable from `start` by applying exactly one
/// rule at any position where its left-hand side occurs.
fn one_step_molecules(rules: &[Rule], start: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for rule in rules {
        let lhs_len = rule.lhs.len();
        let mut pos = 0usize;
        while pos + lhs_len <= start.len() {
            match start[pos..].find(&rule.lhs) {
                None => break,
                Some(off) => {
                    let i = pos + off;
                    let mut cand = String::with_capacity(start.len() + rule.rhs.len());
                    cand.push_str(&start[..i]);
                    cand.push_str(&rule.rhs);
                    cand.push_str(&start[i + lhs_len..]);
                    out.insert(cand);
                    pos = i + 1; // allow overlapping matches
                }
            }
        }
    }
    out
}

fn part_one(input: &str) -> Result<usize, String> {
    let (rules, start) = parse_input(input)?;
    Ok(one_step_molecules(&rules, &start).len())
}

/// Atom vocabulary of the puzzle inputs, re-derived by inspection of the
/// live input (only these 1- and 2-character symbols occur); [tokenize]
/// hard-fails if anything else shows up. Tokenization is unambiguous
/// because lowercase letters only ever form the single symbol `e`.
const ATOMS: [&str; 17] = [
    "Al", "Ar", "Ca", "Mg", "Rn", "Si", "Th", "Ti", "B", "C", "F", "H", "N",
    "O", "P", "Y", "e",
];

fn sym_index(a: &str) -> u8 {
    match a {
        "Al" => 0,
        "Ar" => 1,
        "Ca" => 2,
        "Mg" => 3,
        "Rn" => 4,
        "Si" => 5,
        "Th" => 6,
        "Ti" => 7,
        "B" => 8,
        "C" => 9,
        "F" => 10,
        "H" => 11,
        "N" => 12,
        "O" => 13,
        "P" => 14,
        "Y" => 15,
        "e" => 16,
        _ => panic!("unknown atom {a:?}"),
    }
}

/// Split `s` into atom symbols (longest match first). Fails if any atom is
/// not in [ATOMS].
fn tokenize(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < s.len() {
        let mut found = 0usize;
        for len in [2usize, 1] {
            if i + len <= s.len() && ATOMS.iter().any(|&a| a == &s[i..i + len]) {
                found = len;
                break;
            }
        }
        if found == 0 {
            return Err(format!("unknown atom at byte {} in {:?}", i, s));
        }
        out.push(s[i..i + found].to_string());
        i += found;
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Part Two: minimum-cost parse of the medicine, rooted at `e`.
// ---------------------------------------------------------------------------

/// Parse-tree node: an atom optionally expanded via one production.
#[derive(Debug)]
struct Node {
    atom: u8,
    /// Children (the production parts); empty means the atom is kept as-is.
    children: Vec<Node>,
}

impl Node {
    fn step_count(&self) -> usize {
        self.children
            .iter()
            .map(|c| c.step_count())
            .sum::<usize>()
            + (!self.children.is_empty() as usize)
    }

    fn leaves(&self, out: &mut String) {
        if self.children.is_empty() {
            out.push_str(ATOMS[self.atom as usize]);
        } else {
            for c in &self.children {
                c.leaves(out);
            }
        }
    }
}

const INF: u32 = 1 << 30;

fn add_capped(x: u32, y: u32) -> u32 {
    x.saturating_add(y).min(INF)
}

/// Per-cell reconstruction info: u8 production id, one pad byte, then the
/// split points s_1..s_{k-1} as little-endian u16 (room for arity 8).
const CELL_BYTES: usize = 1 + 1 + 7 * 2;

struct Parser {
    n: usize,
    w: Vec<u8>,
    prods: Vec<Vec<Vec<u8>>>,
    /// `f[a][i*n+j]` = min steps for atom `a` to derive `w[i..j)`.
    f: Vec<Vec<u32>>,
    info: Vec<u8>,
}

/// Min-plus convolution layer: `cur[i,s+j] = min over i<m<j of
/// prev[i,s+m] + frp[m,s+j]` (s = n+1 stride, columns reach j = n),
/// recording the argmin `m` in `amin`.
fn fold_layer(
    frp: &[u32],
    prev: &[u32],
    cur: &mut [u32],
    amin: &mut [u16],
    n: usize,
) {
    let s = n + 1;
    cur.fill(INF);
    for len in 2..=n {
        for i in 0..=n - len {
            let j = i + len;
            let prow = i * s;
            let mut best = INF;
            let mut bm: usize = 0;
            for m in (i + 1)..j {
                let v1 = prev[prow + m];
                if v1 >= INF {
                    continue;
                }
                let v = add_capped(v1, frp[m * s + j]);
                if v < best {
                    best = v;
                    bm = m;
                }
            }
            cur[prow + j] = best;
            amin[prow + j] = bm as u16;
        }
    }
}

impl Parser {
    fn new(w: Vec<u8>, prods: Vec<Vec<Vec<u8>>>) -> Self {
        let n = w.len();
        // Interval tables use stride n+1 because the end column can be n.
        let s = n + 1;
        let size = n * s;
        let mut f = vec![vec![INF; size]; ATOMS.len()];
        for i in 0..n {
            for a in 0..ATOMS.len() {
                if w[i] == a as u8 {
                    f[a][i * s + i + 1] = 0;
                }
            }
        }
        Parser {
            n,
            w,
            prods,
            f,
            info: vec![0u8; ATOMS.len() * size * CELL_BYTES],
        }
    }

    /// Fill `f` to the least fixpoint of the interval-cost equations.
    /// Grammar atoms are mutually recursive (e.g. H⇄O), so one atom-order
    /// sweep is not enough: repeatedly relax every production against the
    /// current (in-place updated) tables until a full pass changes nothing.
    /// Values only ever decrease as integers bounded below by 0, so this
    /// terminates. Every recorded improvement corresponds to a concrete
    /// parse tree, keeping the tables exact upper bounds on the min cost.
    fn compute(&mut self) {
        let n = self.n;
        let s = n + 1;
        let size = n * s;
        let max_k = self
            .prods
            .iter()
            .flatten()
            .map(|p| p.len())
            .max()
            .unwrap_or(1);
        let mut args: Vec<Vec<u16>> = vec![vec![0u16; size]; max_k];
        let mut buf_a = vec![INF; size];
        let mut buf_b = vec![INF; size];

        loop {
            let mut changed = false;
            for a in 0..ATOMS.len() {
                for (pid, prod) in self.prods[a].iter().enumerate() {
                    let k = prod.len();
                    // Two ping-pong buffers hold the F layers; args keep the
                    // layer argmins for split tracing right after.
                    let mut prev: &mut Vec<u32> = &mut buf_a;
                    let mut cur: &mut Vec<u32> = &mut buf_b;
                    prev.copy_from_slice(&self.f[prod[0] as usize]);
                    for q in 1..k {
                        let frp = &self.f[prod[q] as usize];
                        fold_layer(frp, &*prev, cur, &mut args[q], n);
                        std::mem::swap(&mut prev, &mut cur);
                    }
                    let last = &*prev;
                    for t in 0..size {
                        let v = last[t];
                        if v >= INF {
                            continue;
                        }
                        let nv = v + 1;
                        if nv < self.f[a][t] {
                            self.f[a][t] = nv;
                            changed = true;
                            let row = t / s;
                            let col = t % s;
                            let off = (a * size + t) * CELL_BYTES;
                            self.info[off] = pid as u8;
                            let splits = Self::trace_splits(n, &args[1..k], row, col, k);
                            for (slot, m) in splits.iter().enumerate() {
                                let pos = off + 2 + 2 * slot;
                                self.info[pos] = *m as u8;
                                self.info[pos + 1] = (*m >> 8) as u8;
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    fn cost(&self, a: u8, i: usize, j: usize) -> u32 {
        self.f[a as usize][i * (self.n + 1) + j]
    }

    /// Fold one production's parts into the layer tables: returns the final
    /// combined table (parts 0..k-1 fused) plus each layer's argmins. For
    /// arity 1 the "fold" is just part 0's own f-table.
    fn fold_prod(&self, prod: &[u8]) -> (Vec<u32>, Vec<Vec<u16>>) {
        let n = self.n;
        let size = self.n * (n + 1);
        let k = prod.len();
        if k == 1 {
            return (self.f[prod[0] as usize].clone(), Vec::new());
        }
        let mut args: Vec<Vec<u16>> = vec![vec![0u16; size]; k - 1];
        let mut buf_a = vec![INF; size];
        let mut buf_b = vec![INF; size];
        let mut prev: &mut Vec<u32> = &mut buf_a;
        let mut cur: &mut Vec<u32> = &mut buf_b;
        prev.copy_from_slice(&self.f[prod[0] as usize]);
        for q in 1..k {
            let frp = &self.f[prod[q] as usize];
            fold_layer(frp, &*prev, cur, &mut args[q - 1], n);
            std::mem::swap(&mut prev, &mut cur);
        }
        ((&*prev).clone(), args)
    }

    /// Trace the optimal split points s_1..s_{k-1} for a span [row, col]
    /// through the layer argmins (which map s_q from s_{q+1}).
    fn trace_splits(n: usize, args: &[Vec<u16>], row: usize, col: usize, k: usize) -> Vec<usize> {
        let s = n + 1;
        let mut out = Vec::with_capacity(k - 1);
        let mut r_end = col;
        for q in (1..k).rev() {
            let m = args[q - 1][row * s + r_end] as usize;
            out.push(m);
            r_end = m;
        }
        out.reverse();
        out
    }

    /// The answer must start by applying some production of `e` (there are
    /// several), so relax nothing else about the root: evaluate every `e`
    /// production against the finished tables and keep the cheapest.
    fn root_search(&self) -> Option<(usize, u32, (Vec<u32>, Vec<Vec<u16>>))> {
        let e = sym_index("e") as usize;
        let t_root = self.n; // flat index of span (0, n): 0 * stride + n
        let mut win: Option<(usize, u32, (Vec<u32>, Vec<Vec<u16>>))> = None;
        for (pid, prod) in self.prods[e].iter().enumerate() {
            let (last, args) = self.fold_prod(prod);
            let v = last[t_root];
            if v >= INF {
                continue;
            }
            let nv = v + 1;
            match win {
                Some((_, wcost, _)) if nv > wcost => {}
                _ => win = Some((pid, nv, (last, args))),
            }
        }
        win
    }

    /// Recursively reconstruct the min-cost parse for `a` over `w[i..j)`
    /// using the recorded `info`.
    fn rebuild(&self, a: u8, i: usize, j: usize) -> Result<Node, String> {
        if self.cost(a, i, j) >= INF {
            return Err(format!(
                "atom {:?} cannot derive span [{i},{j})",
                ATOMS[a as usize]
            ));
        }
        if j == i + 1 {
            if self.w[i] != a {
                return Err(format!("leaf mismatch at {i}"));
            }
            return Ok(Node { atom: a, children: Vec::new() });
        }
        let s = self.n + 1;
        let size = self.n * s;
        let off = ((a as usize) * size + i * s + j) * CELL_BYTES;
        let pid = self.info[off] as usize;
        let prod = self
            .prods[a as usize]
            .get(pid)
            .ok_or_else(|| "bad production id".to_string())?;
        let k = prod.len();
        let mut bounds = vec![0usize; k + 1];
        bounds[0] = i;
        bounds[k] = j;
        for q in 0..k - 1 {
            let pos = off + 2 + 2 * q;
            let v = self.info[pos] as usize | ((self.info[pos + 1] as usize) << 8);
            bounds[q + 1] = v;
        }
        let mut children = Vec::new();
        for q in 0..k {
            children.push(self.rebuild(prod[q], bounds[q], bounds[q + 1])?);
        }
        Ok(Node { atom: a, children })
    }
}

fn part_two(input: &str) -> Result<usize, String> {
    let (rules, target) = parse_input(input)?;

    let w: Vec<u8> = tokenize(&target)
        .map_err(|e| format!("target: {e}"))?
        .iter()
        .map(|a| sym_index(a))
        .collect();
    if w.is_empty() || w.contains(&sym_index("e")) {
        return Err("unexpected target shape".to_string());
    }

    // All LHS must be single atoms for the parse-tree argument to hold.
    let mut prods: Vec<Vec<Vec<u8>>> = vec![Vec::new(); ATOMS.len()];
    for rule in &rules {
        let lhs = tokenize(&rule.lhs).map_err(|e| format!("lhs {:?}: {e}", rule.lhs))?;
        if lhs.len() != 1 {
            return Err(format!(
                "multi-atom lhs {:?} breaks the CFG argument",
                rule.lhs
            ));
        }
        let rhs = tokenize(&rule.rhs).map_err(|e| format!("rhs {:?}: {e}", rule.rhs))?;
        if rhs.is_empty() {
            return Err("empty rhs".to_string());
        }
        let parts: Vec<u8> = rhs.iter().map(|a| sym_index(a)).collect();
        prods[sym_index(&lhs[0]) as usize].push(parts);
    }

    let mut parser = Parser::new(w, prods);
    parser.compute();
    let (epid, ans, _root_tables) =
        parser.root_search().ok_or("medicine not derivable from e")?;
    let ans = ans as usize;
    let prod = &parser.prods[sym_index("e") as usize][epid];

    // Rebuild the whole derivation and check it really yields the medicine
    // in exactly `ans` steps.
    let root = {
        // Local fold of the winning e-production gives its split points.
        let (_, args) = parser.fold_prod(prod);
        let splits = Parser::trace_splits(parser.n, &args, 0, parser.n, prod.len());
        let mut children = Vec::new();
        let mut bounds = vec![0usize; prod.len() + 1];
        bounds[prod.len()] = parser.n;
        for (q, m) in splits.iter().enumerate() {
            bounds[q + 1] = *m;
        }
        for q in 0..prod.len() {
            children.push(parser.rebuild(prod[q], bounds[q], bounds[q + 1])?);
        }
        Node {
            atom: sym_index("e"),
            children,
        }
    };
    let mut got = String::new();
    root.leaves(&mut got);
    if got != target {
        return Err(format!("replay mismatch:\n  expect {target}\n  got    {got}"));
    }
    if root.step_count() != ans {
        return Err(format!(
            "step count {} != dp answer {ans}",
            root.step_count()
        ));
    }
    Ok(ans)
}

fn load_input() -> String {
    for dir in [env::current_dir().unwrap(), env!("CARGO_MANIFEST_DIR").into()] {
        let p = dir.join("input.txt");
        if let Ok(text) = fs::read_to_string(p) {
            return text;
        }
    }
    panic!("input.txt not found");
}

fn main() {
    let input = load_input();
    let part_a = part_one(&input).expect("part one");
    let part_b = part_two(&input).expect("part two");
    println!("Part A (distinct molecules after one replacement) : {part_a}");
    println!("Part B (fewest steps from e to the medicine) : {part_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement example, re-derived verbatim from the live puzzle page:
    /// starting from HOH with these three rules, one replacement yields the
    /// five candidates HOOH (twice via different Hs), HOHO, OHOH, HHHH —
    /// four distinct molecules because HOOH appears twice.
    const RULES_EXAMPLE: &str = "H => HO\nH => OH\nO => HH\nHOH";

    #[test]
    fn hoh_yields_four_distinct_molecules() {
        assert_eq!(part_one(RULES_EXAMPLE).unwrap(), 4);
    }

    /// Statement note, re-derived from the live page: Santa's favorite
    /// molecule HOHOHO becomes 7 distinct molecules (over nine replacements:
    /// six from H, three from O).
    #[test]
    fn hohohoho_yields_seven_distinct_molecules() {
        let input = "H => HO\nH => OH\nO => HH\nHOHOHO";
        assert_eq!(part_one(input).unwrap(), 7);
    }

    /// Statement note: the machine replaces without regard for surrounding
    /// characters — with rule H => OO applied to H2O the result is OO2O.
    #[test]
    fn h2o_with_h_to_oo_is_single_candidate_oo2o() {
        let input = "H => OO\nH2O";
        let (rules, start) = parse_input(input).unwrap();
        let mols = one_step_molecules(&rules, &start);
        assert_eq!(mols.len(), 1);
        assert!(mols.contains("OO2O"));
    }

    /// Part Two statement example, re-derived verbatim from the live page:
    /// with these five rules, HOH is made in 3 steps
    /// (e => O, O => HH, H => OH on the second H).
    const RULES_PART_TWO: &str = "e => H\ne => O\nH => HO\nH => OH\nO => HH";

    #[test]
    fn hoh_made_in_three_steps_from_e() {
        let input = format!("{RULES_PART_TWO}\nHOH");
        assert_eq!(part_two(&input).unwrap(), 3);
    }

    /// Part Two statement note: Santa's favorite molecule HOHOHO can be made
    /// in 6 steps.
    #[test]
    fn hohohoho_made_in_six_steps_from_e() {
        let input = format!("{RULES_PART_TWO}\nHOHOHO");
        assert_eq!(part_two(&input).unwrap(), 6);
    }
}