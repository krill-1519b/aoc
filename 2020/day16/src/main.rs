use std::fs;
use std::path::Path;

struct Rule {
    name: String,
    ranges: Vec<(i64, i64)>,
}

struct Notes {
    rules: Vec<Rule>,
    your_ticket: Vec<i64>,
    nearby: Vec<Vec<i64>>,
}

fn parse(input: &str) -> Notes {
    let mut rules = Vec::new();
    let mut your_ticket = Vec::new();
    let mut nearby = Vec::new();
    let mut section = 0; // 0=rules, 1=your ticket, 2=nearby
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(first) = line.chars().next() {
            if first.is_ascii_digit() {
                let values: Vec<i64> =
                    line.split(',').map(|v| v.trim().parse().unwrap()).collect();
                match section {
                    1 => your_ticket = values,
                    2 => nearby.push(values),
                    _ => {}
                }
                continue;
            }
        }
        match line {
            "your ticket:" => section = 1,
            "nearby tickets:" => section = 2,
            _ => {
                section = 0;
                let (name, rest) = line.split_once(':').unwrap();
                let mut ranges = Vec::new();
                for part in rest.split(" or ") {
                    let (lo, hi) = part.split_once('-').unwrap();
                    ranges.push((lo.trim().parse().unwrap(), hi.trim().parse().unwrap()));
                }
                rules.push(Rule { name: name.to_string(), ranges });
            }
        }
    }
    Notes { rules, your_ticket, nearby }
}

fn value_valid(rules: &[Rule], v: i64) -> bool {
    rules.iter().any(|r| r.ranges.iter().any(|&(lo, hi)| v >= lo && v <= hi))
}

/// Part A: sum of nearby values invalid for every field.
fn error_rate(notes: &Notes) -> i64 {
    notes
        .nearby
        .iter()
        .flatten()
        .filter(|&&v| !value_valid(&notes.rules, v))
        .sum()
}

/// Nearby tickets with no invalid values.
fn valid_tickets(notes: &Notes) -> Vec<Vec<i64>> {
    notes
        .nearby
        .iter()
        .filter(|t| t.iter().all(|&v| value_valid(&notes.rules, v)))
        .cloned()
        .collect()
}

/// Part B: assign rules to positions; product of your-ticket values at
/// positions whose rule starts with "departure".
fn departure_product(notes: &Notes) -> i64 {
    let tickets = valid_tickets(notes);
    let n_fields = notes.rules.len();
    // candidates[pos] = rules that could occupy that position
    let mut candidates: Vec<Vec<usize>> =
        (0..n_fields).map(|pos| {
            (0..n_fields)
                .filter(|&r| {
                    tickets.iter().all(|t| {
                        notes.rules[r].ranges.iter().any(|&(lo, hi)| {
                            t[pos] >= lo && t[pos] <= hi
                        })
                    })
                })
                .collect()
        }).collect();
    // Iteratively eliminate: each rule used exactly once.
    let mut assigned: Vec<Option<usize>> = vec![None; n_fields];
    loop {
        let mut changed = false;
        for pos in 0..n_fields {
            if candidates[pos].len() == 1 {
                let r = candidates[pos][0];
                if assigned[pos].is_none() {
                    assigned[pos] = Some(r);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
        // Remove assigned rules from other positions' candidates.
        for pos in 0..n_fields {
            if let Some(r) = assigned[pos] {
                candidates[pos] = vec![r];
                for other in 0..n_fields {
                    if other != pos {
                        candidates[other].retain(|&x| x != r);
                    }
                }
            }
        }
        if assigned.iter().all(|a| a.is_some()) {
            break;
        }
    }
    assert!(assigned.iter().all(|a| a.is_some()), "ambiguous field assignment");
    let mut product = 1i64;
    for (pos, &r) in assigned.iter().enumerate() {
        let r = r.unwrap();
        if notes.rules[r].name.starts_with("departure") {
            product *= notes.your_ticket[pos];
        }
    }
    product
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let notes = parse(&input);
    println!("Part A (ticket scanning error rate) : {}", error_rate(&notes));
    println!("Part B (departure fields product) : {}", departure_product(&notes));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
class: 1-3 or 5-7
row: 6-11 or 33-44
seat: 13-40 or 45-50

your ticket:
7,1,14

nearby tickets:
7,3,47
40,4,50
55,2,20
38,6,12
";

    #[test]
    fn part_a_example() {
        assert_eq!(error_rate(&parse(EXAMPLE)), 71);
    }

    #[test]
    fn part_b_example() {
        // Statement's part-two example, with departure-prefixed field names:
        // row=position 0 (11), class=position 1 (12), seat=position 2 (13).
        let notes = "\
departure class: 0-1 or 4-19
departure row: 0-5 or 8-19
departure seat: 0-13 or 16-19

your ticket:
11,12,13

nearby tickets:
3,9,18
15,1,5
5,14,9
";
        // 11 * 12 * 13 = 1716
        assert_eq!(departure_product(&parse(notes)), 1716);
    }
}