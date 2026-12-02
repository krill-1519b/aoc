use std::collections::HashMap;
use std::env;
use std::fs;

/// Properties the My First Crime Scene Analysis Machine can detect,
/// as listed in the puzzle statement.
const PROPERTIES: [&str; 10] = [
    "children", "cats", "samoyeds", "pomeranians", "akitas", "vizslas", "goldfish", "trees",
    "cars", "perfumes",
];

/// What the MFCSAM printed on the ticker tape in the puzzle statement.
const TAPE: &[(usize, u32)] = &[
    (0, 3),   // children
    (1, 7),   // cats
    (2, 2),   // samoyeds
    (3, 3),   // pomeranians
    (4, 0),   // akitas
    (5, 0),   // vizslas
    (6, 5),   // goldfish
    (7, 3),   // trees
    (8, 2),   // cars
    (9, 1),   // perfumes
];

#[derive(Debug)]
struct Sue {
    num: u32,
    /// Facts remembered about this Sue; absent properties are simply unknown.
    facts: HashMap<String, u32>,
}

/// Parse lines of the form
/// `Sue <num>: <prop>: <n>, <prop>: <n>, ...`
fn parse_sues(input: &str) -> Result<Vec<Sue>, String> {
    let mut out = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (head, rest) = line.split_once(':').ok_or_else(|| format!("no colon in: {line}"))?;
        let mut w = head.split_whitespace();
        let (sue_tok, num) = match (w.next(), w.next()) {
            (Some(s), Some(n)) => (s, n),
            _ => return Err(format!("no Sue id in: {line}")),
        };
        if sue_tok != "Sue" || num.parse::<u32>().is_err() || w.next().is_some() {
            return Err(format!("unexpected header in: {line}"));
        }
        let num = match num.parse::<u32>() {
            Ok(n) => n,
            Err(_) => return Err(format!("non-numeric Sue number in: {line}")),
        };
        let mut facts = HashMap::new();
        for pair in rest.split(',') {
            let (prop, val) = pair
                .split_once(':')
                .ok_or_else(|| format!("bad fact in: {line}"))?;
            let prop = prop.trim();
            if !PROPERTIES.contains(&prop) {
                return Err(format!("unknown property in: {line}"));
            }
            facts.insert(
                prop.to_string(),
                val.trim()
                    .parse::<u32>()
                    .map_err(|_| format!("non-numeric value for {prop} in: {line}"))?,
            );
        }
        out.push(Sue { num, facts });
    }
    Ok(out)
}

/// The MFCSAM ticker-tape readings keyed by property name.
fn tape() -> HashMap<&'static str, u32> {
    TAPE.iter().map(|&(i, v)| (PROPERTIES[i], v)).collect()
}

/// Number of the Sue whose remembered facts are all consistent with the
/// ticker tape under the given consistency rule; returns it only when
/// exactly one Sue qualifies.
fn unique_match(sues: &[Sue], consistent: impl Fn(&str, u32) -> bool) -> Option<u32> {
    let mut nums = sues
        .iter()
        .filter(|s| s.facts.iter().all(|(k, v)| consistent(k, *v)))
        .map(|s| s.num)
        .collect::<Vec<_>>();
    match nums.pop() {
        Some(n) if nums.is_empty() => Some(n),
        _ => None,
    }
}

/// Part One: every reported value must equal the tape value. Properties
/// missing from a Sue's list are unknown, not zero.
fn part_one(sues: &[Sue]) -> Option<u32> {
    let t = tape();
    unique_match(sues, |prop, v| t.get(prop) == Some(&v))
}

/// Part Two: the retroencabulator makes some readings approximate — cats and
/// trees mean "greater than" the printed number, pomeranians and goldfish
/// mean "fewer than"; every other property still matches exactly.
fn part_two(sues: &[Sue]) -> Option<u32> {
    let t = tape();
    unique_match(sues, |prop, v| match prop {
        "cats" | "trees" => v > t[prop],
        "pomeranians" | "goldfish" => v < t[prop],
        _ => t.get(prop) == Some(&v),
    })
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
    let sues = parse_sues(&load_input()).expect("input parses");
    let part_a = part_one(&sues).expect("exactly one exact-match Sue");
    let part_b = part_two(&sues).expect("exactly one range-consistent Sue");
    println!("Part A (Sue matching every MFCSAM reading) : {part_a}");
    println!("Part B (Sue matching the retroencabulated readings) : {part_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_statement_style_lines() {
        let sues = parse_sues("\
Sue 1: children: 1, cars: 8, vizslas: 7
Sue 2: akitas: 10, perfumes: 10, children: 5
").unwrap();
        assert_eq!(sues.len(), 2);
        assert_eq!(sues[0].num, 1);
        assert_eq!(sues[0].facts.get("children"), Some(&1));
        assert_eq!(sues[0].facts.get("cars"), Some(&8));
        assert_eq!(sues[0].facts.get("vizslas"), Some(&7));
        assert_eq!(sues[1].num, 2);
        assert_eq!(sues[1].facts.get("akitas"), Some(&10));
    }

    #[test]
    fn rejects_unknown_property_and_bad_header() {
        assert!(parse_sues("Sue 1: hamsters: 4\n").is_err());
        assert!(parse_sues("Bob 1: cars: 2\n").is_err());
    }

    #[test]
    fn exact_match_uses_ticker_tape_values() {
        // Every reported value equals the MFCSAM tape; she matches even
        // though several properties are missing ("things missing from your
        // list aren't zero").
        let sues = parse_sues("\
Sue 7: goldfish: 5, pomeranians: 3, trees: 3
").unwrap();
        assert_eq!(part_one(&sues), Some(7));
    }

    #[test]
    fn single_wrong_value_disqualifies() {
        // cars is 2 on the tape, so Sue 3 cannot be the giver.
        let sues = parse_sues("\
Sue 3: cars: 5, pomeranians: 3
").unwrap();
        assert_eq!(part_one(&sues), None);
    }

    #[test]
    fn zero_valued_properties_must_be_reported_as_zero() {
        // akitas and vizslas read 0; a Sue reporting nonzero values for
        // them does not match, while one reporting nothing does.
        let sues = parse_sues("\
Sue 4: akitas: 0, vizslas: 0, cats: 7
Sue 5: akitas: 1
").unwrap();
        assert_eq!(part_one(&sues), Some(4)); // Sue 5 reports akitas: 1 ≠ 0
        let sues = parse_sues("\
Sue 4: akitas: 0, vizslas: 0, cats: 7
").unwrap();
        assert_eq!(part_one(&sues), Some(4));
    }

    #[test]
    fn full_matching_set_from_statement_tape() {
        let sues = parse_sues("\
Sue 9: children: 3, cats: 7, samoyeds: 2, pomeranians: 3, akitas: 0, \
vizslas: 0, goldfish: 5, trees: 3, cars: 2, perfumes: 1
").unwrap();
        assert_eq!(part_one(&sues), Some(9));
    }

    // Part Two ("the output from the machine isn't exact values"): cats and
    // trees readings mean *greater than* that many; pomeranians and goldfish
    // readings mean *fewer than*; all other properties still match exactly.

    #[test]
    fn part_two_range_semantics() {
        // cats must be > 7, pomeranians < 3: 8 and 2 qualify, 7 and 3 do not.
        let ok = parse_sues("Sue 1: cats: 8, pomeranians: 2\n").unwrap();
        assert_eq!(part_two(&ok), Some(1));
        let edge_high = parse_sues("Sue 2: cats: 7\n").unwrap();
        assert_eq!(part_two(&edge_high), None);
        let edge_low = parse_sues("Sue 3: pomeranians: 3\n").unwrap();
        assert_eq!(part_two(&edge_low), None);
    }

    #[test]
    fn part_two_trees_and_goldfish_ranges() {
        // trees must be > 3, goldfish < 5.
        let ok = parse_sues("Sue 4: trees: 4, goldfish: 4\n").unwrap();
        assert_eq!(part_two(&ok), Some(4));
        let bad = parse_sues("Sue 5: trees: 3, goldfish: 5\n").unwrap();
        assert_eq!(part_two(&bad), None);
    }

    #[test]
    fn part_two_other_properties_still_exact() {
        // The retroencabulator only distorts four readings: e.g. cars still
        // has to equal 2, not fall in any range.
        let ok = parse_sues("Sue 6: cars: 2, children: 3\n").unwrap();
        assert_eq!(part_two(&ok), Some(6));
        let off_by_one = parse_sues("Sue 7: cars: 1, children: 3\n").unwrap();
        assert_eq!(part_two(&off_by_one), None);
    }
}