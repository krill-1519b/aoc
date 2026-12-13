use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::Path;

/// color -> list of (count, contained color)
type Rules = HashMap<String, Vec<(u32, String)>>;

fn parse(input: &str) -> Rules {
    let mut rules: Rules = HashMap::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let outer = line
            .split(" bags contain ")
            .next()
            .unwrap()
            .trim()
            .to_string();
        let contents = line.split(" bags contain ").nth(1).unwrap();
        let contents = contents.trim_end_matches('.');
        let mut inner = Vec::new();
        if contents != "no other bags" {
            for item in contents.split(", ") {
                let mut parts = item.splitn(2, ' ');
                let count: u32 = parts.next().unwrap().parse().unwrap();
                // "1 bright white bag" -> color is the first two words
                let mut words = parts.next().unwrap().split(' ');
                let color = format!("{} {}", words.next().unwrap(), words.next().unwrap());
                inner.push((count, color));
            }
        }
        rules.insert(outer, inner);
    }
    rules
}

/// Part A: how many colors can eventually contain at least one shiny gold bag?
fn count_can_contain(rules: &Rules) -> usize {
    // Reverse edges: contained -> containers
    let mut reverse: HashMap<&str, Vec<&str>> = HashMap::new();
    for (outer, inner) in rules {
        for (_, color) in inner {
            reverse.entry(color.as_str()).or_default().push(outer.as_str());
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("shiny gold");
    while let Some(color) = queue.pop_front() {
        if let Some(containers) = reverse.get(color) {
            for &c in containers {
                if seen.insert(c) {
                    queue.push_back(c);
                }
            }
        }
    }
    seen.len()
}

/// Part B: total number of bags inside a single shiny gold bag.
fn bags_inside(rules: &Rules) -> u32 {
    fn total(rules: &Rules, color: &str, memo: &mut HashMap<String, u32>) -> u32 {
        if let Some(&t) = memo.get(color) {
            return t;
        }
        let mut sum = 0;
        if let Some(inner) = rules.get(color) {
            for &(count, ref c) in inner {
                sum += count * (1 + total(rules, c, memo));
            }
        }
        memo.insert(color.to_string(), sum);
        sum
    }
    total(rules, "shiny gold", &mut HashMap::new())
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let rules = parse(&input);
    println!("Part A (colors that can contain a shiny gold bag) : {}", count_can_contain(&rules));
    println!("Part B (bags inside a single shiny gold bag) : {}", bags_inside(&rules));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
light red bags contain 1 bright white bag, 2 muted yellow bags.
dark orange bags contain 3 bright white bags, 4 muted yellow bags.
bright white bags contain 1 shiny gold bag.
muted yellow bags contain 2 shiny gold bags, 9 faded blue bags.
shiny gold bags contain 1 dark olive bag, 2 vibrant plum bags.
dark olive bags contain 3 faded blue bags, 4 dotted black bags.
vibrant plum bags contain 5 faded blue bags, 6 dotted black bags.
faded blue bags contain no other bags.
dotted black bags contain no other bags.
";

    #[test]
    fn part_a_example() {
        assert_eq!(count_can_contain(&parse(EXAMPLE)), 4);
    }

    #[test]
    fn part_b_example() {
        // Statement's part two example: a single shiny gold bag holds 32 bags.
        assert_eq!(bags_inside(&parse(EXAMPLE)), 32);
    }

    #[test]
    fn part_b_chain_example() {
        // Statement's second example: a chain of 2-of-each bags -> 126.
        let chain = "\
shiny gold bags contain 2 dark red bags.
dark red bags contain 2 dark orange bags.
dark orange bags contain 2 dark yellow bags.
dark yellow bags contain 2 dark green bags.
dark green bags contain 2 dark blue bags.
dark blue bags contain 2 dark violet bags.
dark violet bags contain no other bags.
";
        assert_eq!(bags_inside(&parse(chain)), 126);
    }
}