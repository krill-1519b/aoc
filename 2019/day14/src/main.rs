use std::collections::HashMap;
use std::fs;

#[derive(Debug)]
struct Reaction {
    inputs: Vec<(String, i64)>,
    output: (String, i64),
}

fn parse_qty_name(s: &str) -> (String, i64) {
    let mut it = s.split_whitespace();
    let qty: i64 = it.next().expect("quantity").parse().expect("numeric quantity");
    let name = it.next().expect("chemical name").to_string();
    assert!(it.next().is_none(), "unexpected trailing text in {s:?}");
    (name, qty)
}

fn parse_input(text: &str) -> Vec<Reaction> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (lhs, rhs) = line.split_once("=>").expect("reaction needs =>");
            let inputs = lhs.split(',').map(parse_qty_name).collect();
            let output = parse_qty_name(rhs);
            Reaction { inputs, output }
        })
        .collect()
}

/// Minimum ORE needed to produce exactly `fuel` units of FUEL. Reactions run
/// only in whole multiples; leftovers are allowed (and wasted). Order matters:
/// a chemical's producing reaction must batch AFTER every reaction that
/// consumes it has settled its demand, so process chemicals product-first via
/// Kahn's algorithm on edges "product -> ingredient". Then one greedy pass:
/// each producer runs ceil(demand / output) times — extra output is waste that
/// no later step can use, since all its consumers already ran.
fn ore_for(reactions: &[Reaction], fuel: i64) -> i64 {
    // Every non-ORE chemical is produced by exactly one reaction.
    let mut producer: HashMap<&str, usize> = HashMap::new();
    for (idx, r) in reactions.iter().enumerate() {
        assert_ne!(r.output.0, "ORE", "ORE is not produced by any reaction");
        assert!(
            producer.insert(r.output.0.as_str(), idx).is_none(),
            "{} produced twice",
            r.output.0
        );
    }
    // Node set: every chemical that appears anywhere except ORE.
    let mut nodes: HashMap<&str, ()> = HashMap::new();
    for r in reactions {
        nodes.insert(r.output.0.as_str(), ());
        for (name, _) in &r.inputs {
            if name != "ORE" {
                nodes.insert(name.as_str(), ());
            }
        }
    }
    // in_degree[c] counts reactions consuming c; each must precede producer(c).
    let mut in_degree: HashMap<&str, usize> = nodes.keys().map(|&k| (k, 0)).collect();
    for r in reactions {
        for (name, _) in &r.inputs {
            if name != "ORE" {
                *in_degree.get_mut(name.as_str()).unwrap() += 1;
            }
        }
    }
    let mut queue: Vec<&str> = in_degree.iter().filter(|(_, &d)| d == 0).map(|(&c, _)| c).collect();
    let mut order: Vec<&str> = Vec::with_capacity(queue.len());
    let mut pos = 0;
    while pos < queue.len() {
        let chem = queue[pos];
        pos += 1;
        order.push(chem);
        if let Some(&idx) = producer.get(chem) {
            for (name, _) in &reactions[idx].inputs {
                if name == "ORE" {
                    continue;
                }
                let d = in_degree.get_mut(name.as_str()).unwrap();
                *d -= 1;
                if *d == 0 {
                    queue.push(name);
                }
            }
        }
    }
    assert_eq!(order.len(), nodes.len(), "reaction network has a cycle");

    let mut required: HashMap<&str, i64> = HashMap::new();
    required.insert("FUEL", fuel);
    let mut ore: i64 = 0;
    for chem in &order {
        let need = required.get(chem).copied().unwrap_or(0);
        if need == 0 {
            continue;
        }
        let r = &reactions[producer[chem]];
        let runs = (need + r.output.1 - 1) / r.output.1;
        for (name, qty) in &r.inputs {
            if name == "ORE" {
                ore += runs * qty;
            } else {
                *required.entry(name.as_str()).or_insert(0) += runs * qty;
            }
        }
    }
    ore
}

const ORE_BUDGET: i64 = 1_000_000_000_000;

/// Largest fuel amount whose ORE cost fits the budget. ore_for is monotonic
/// in the fuel count, so bracket by doubling, then bisect. (Batching makes
/// the cost-per-fuel drop as quantities grow, so the answer can exceed a
/// naive budget ÷ unit-cost division.)
fn max_fuel(reactions: &[Reaction], budget: i64) -> i64 {
    let mut hi: i64 = 1;
    while ore_for(reactions, hi) <= budget {
        hi *= 2;
    }
    let mut lo = hi / 2; // ore_for(lo) <= budget holds; hi does not fit
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        if ore_for(reactions, mid) <= budget {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

fn load_input() -> String {
    let candidates = [
        "input.txt".to_string(),
        format!("{}/input.txt", env!("CARGO_MANIFEST_DIR")),
    ];
    for path in &candidates {
        if let Ok(s) = fs::read_to_string(path) {
            return s;
        }
    }
    eprintln!("error: no input.txt found (looked in cwd and manifest dir)");
    std::process::exit(1);
}

fn main() {
    let reactions = parse_input(&load_input());
    println!("Part A (ORE for 1 FUEL): {}", ore_for(&reactions, 1));
    println!("Part B (max FUEL within {} ORE): {}", ORE_BUDGET, max_fuel(&reactions, ORE_BUDGET));
}
#[cfg(test)]
mod tests {
    use super::*;

    // 31 ORE for 1 FUEL
    const EX1: &str = r"
10 ORE => 10 A
1 ORE => 1 B
7 A, 1 B => 1 C
7 A, 1 C => 1 D
7 A, 1 D => 1 E
7 A, 1 E => 1 FUEL
";
    // 165 ORE for 1 FUEL
    const EX2: &str = r"
9 ORE => 2 A
8 ORE => 3 B
7 ORE => 5 C
3 A, 4 B => 1 AB
5 B, 7 C => 1 BC
4 C, 1 A => 1 CA
2 AB, 3 BC, 4 CA => 1 FUEL
";
    // 13312 ORE for 1 FUEL
    const EX3: &str = r"
157 ORE => 5 NZVS
165 ORE => 6 DCFZ
44 XJWVT, 5 KHKGT, 1 QDVJ, 29 NZVS, 9 GPVTF, 48 HKGWZ => 1 FUEL
12 HKGWZ, 1 GPVTF, 8 PSHF => 9 QDVJ
179 ORE => 7 PSHF
177 ORE => 5 HKGWZ
7 DCFZ, 7 PSHF => 2 XJWVT
165 ORE => 2 GPVTF
3 DCFZ, 7 NZVS, 5 HKGWZ, 10 PSHF => 8 KHKGT
";
    // 180697 ORE for 1 FUEL
    const EX4: &str = r"
2 VPVL, 7 FWMGM, 2 CXFTF, 11 MNCFX => 1 STKFG
17 NVRVD, 3 JNWZP => 8 VPVL
53 STKFG, 6 MNCFX, 46 VJHF, 81 HVMC, 68 CXFTF, 25 GNMV => 1 FUEL
22 VJHF, 37 MNCFX => 5 FWMGM
139 ORE => 4 NVRVD
144 ORE => 7 JNWZP
5 MNCFX, 7 RFSQX, 2 FWMGM, 2 VPVL, 19 CXFTF => 3 HVMC
5 VJHF, 7 MNCFX, 9 VPVL, 37 CXFTF => 6 GNMV
145 ORE => 6 MNCFX
1 NVRVD => 8 CXFTF
1 VJHF, 6 MNCFX => 4 RFSQX
176 ORE => 6 VJHF
";
    // 2210736 ORE for 1 FUEL
    const EX5: &str = r"
171 ORE => 8 CNZTR
7 ZLQW, 3 BMBT, 9 XCVML, 26 XMNCP, 1 WPTQ, 2 MZWV, 1 RJRHP => 4 PLWSL
114 ORE => 4 BHXH
14 VRPVC => 6 BMBT
6 BHXH, 18 KTJDG, 12 WPTQ, 7 PLWSL, 31 FHTLT, 37 ZDVW => 1 FUEL
6 WPTQ, 2 BMBT, 8 ZLQW, 18 KTJDG, 1 XMNCP, 6 MZWV, 1 RJRHP => 6 FHTLT
15 XDBXC, 2 LTCX, 1 VRPVC => 6 ZLQW
13 WPTQ, 10 LTCX, 3 RJRHP, 14 XMNCP, 2 MZWV, 1 ZLQW => 1 ZDVW
5 BMBT => 4 WPTQ
189 ORE => 9 KTJDG
1 MZWV, 17 XDBXC, 3 XCVML => 2 XMNCP
12 VRPVC, 27 CNZTR => 2 XDBXC
15 KTJDG, 12 BHXH => 5 XCVML
3 BHXH, 2 VRPVC => 7 MZWV
121 ORE => 7 VRPVC
7 XCVML => 6 RJRHP
5 BHXH, 4 VRPVC => 5 LTCX
";

    #[test]
    fn statement_examples() {
        // Reaction counts guard against silent extraction drift.
        assert_eq!(parse_input(EX1).len(), 6);
        assert_eq!(parse_input(EX2).len(), 7);
        assert_eq!(parse_input(EX3).len(), 9);
        assert_eq!(parse_input(EX4).len(), 12);
        assert_eq!(parse_input(EX5).len(), 17);
        assert_eq!(ore_for(&parse_input(EX1), 1), 31);
        assert_eq!(ore_for(&parse_input(EX2), 1), 165);
        assert_eq!(ore_for(&parse_input(EX3), 1), 13312);
        assert_eq!(ore_for(&parse_input(EX4), 1), 180697);
        assert_eq!(ore_for(&parse_input(EX5), 1), 2210736);
    }

    #[test]
    fn batching_waste_does_not_leak_into_other_branches() {
        // A comes in batches of 10 but only 5 are wanted; the spares must NOT
        // offset demand elsewhere — all consumers of a chemical run before its
        // producer batches, so leftover output is pure waste.
        let text = "\
        4 ORE => 10 A
        2 ORE => 3 B
        5 A, 2 B => 1 C
        1 C => 1 FUEL";
        // Need 5 A and 2 B for the single C: one A batch (4 ORE) plus one B
        // batch (2 ORE). Total 6; leftover A/B unusable anywhere else.
        assert_eq!(ore_for(&parse_input(text), 1), 6);
    }

    #[test]
    fn fuel_scales_linearly_when_no_batching_kinks() {
        let text = "\
        1 ORE => 2 A
        2 A => 1 FUEL";
        assert_eq!(ore_for(&parse_input(text), 1), 1);
        assert_eq!(ore_for(&parse_input(text), 5), 5);
        assert_eq!(ore_for(&parse_input(text), 1000), 1000);
        assert_eq!(max_fuel(&parse_input(text), 5), 5);
        assert_eq!(max_fuel(&parse_input(text), 4), 4);
    }

    #[test]
    fn part_two_statement_anchors() {
        // From the live Part Two statement: with 1 trillion ORE, the three
        // larger examples yield these maximum FUEL counts. Note they exceed
        // budget ÷ unit cost — bigger batches dilute the per-fuel ORE.
        const BUDGET: i64 = 1_000_000_000_000;
        assert_eq!(max_fuel(&parse_input(EX3), BUDGET), 82892753);
        assert_eq!(max_fuel(&parse_input(EX4), BUDGET), 5586022);
        assert_eq!(max_fuel(&parse_input(EX5), BUDGET), 460664);
    }
}