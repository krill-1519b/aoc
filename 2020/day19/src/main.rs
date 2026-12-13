use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Clone)]
enum Rule {
    Char(char),
    /// Alternatives; each alternative is a sequence of rule ids.
    Seq(Vec<Vec<usize>>),
}

fn parse(input: &str) -> (HashMap<usize, Rule>, Vec<String>) {
    let mut rules = HashMap::new();
    let mut messages = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((id, rest)) = line.split_once(':') {
            let id: usize = id.parse().unwrap();
            let rule = if let Some(inner) =
                rest.trim().strip_prefix('"').and_then(|s| s.strip_suffix('"'))
            {
                Rule::Char(inner.chars().next().unwrap())
            } else {
                Rule::Seq(
                    rest.trim()
                        .split('|')
                        .map(|alt| {
                            alt.trim()
                                .split_whitespace()
                                .map(|s| s.parse().unwrap())
                                .collect()
                        })
                        .collect(),
                )
            };
            rules.insert(id, rule);
        } else {
            messages.push(line.to_string());
        }
    }
    (rules, messages)
}

type Memo = HashMap<(usize, usize), Vec<usize>>;

/// All end offsets reachable by matching `rule` at msg[start..].
/// Positions strictly increase within recursion, so this terminates.
fn ends_at(
    rules: &HashMap<usize, Rule>,
    rule: usize,
    msg: &[u8],
    start: usize,
    memo: &mut Memo,
) -> Vec<usize> {
    if let Some(v) = memo.get(&(rule, start)) {
        return v.clone();
    }
    let mut result: Vec<usize> = Vec::new();
    match &rules[&rule] {
        Rule::Char(c) => {
            if msg.get(start) == Some(&(*c as u8)) {
                result.push(start + 1);
            }
        }
        Rule::Seq(alts) => {
            for alt in alts {
                let mut frontier = vec![start];
                for &sub in alt {
                    let mut next: Vec<usize> = Vec::new();
                    for &p in &frontier {
                        for e in ends_at(rules, sub, msg, p, memo) {
                            if !next.contains(&e) {
                                next.push(e);
                            }
                        }
                    }
                    frontier = next;
                    if frontier.is_empty() {
                        break;
                    }
                }
                result.extend(frontier);
            }
        }
    }
    result.sort_unstable();
    result.dedup();
    memo.insert((rule, start), result.clone());
    result
}

fn count_matches(rules: &HashMap<usize, Rule>, messages: &[String]) -> usize {
    messages
        .iter()
        .filter(|msg| {
            let mut memo = Memo::new();
            let ends = ends_at(rules, 0, msg.as_bytes(), 0, &mut memo);
            ends.contains(&msg.len())
        })
        .count()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let (rules, messages) = parse(&input);
    println!("Part A (messages matching rule 0) : {}", count_matches(&rules, &messages));

    // Part two: rules 8 and 11 are replaced.
    let mut rules2 = rules.clone();
    rules2.insert(8, Rule::Seq(vec![vec![42], vec![42, 8]]));
    rules2.insert(11, Rule::Seq(vec![vec![42, 31], vec![42, 11, 31]]));
    println!(
        "Part B (messages matching rule 0, new rules) : {}",
        count_matches(&rules2, &messages)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
0: 4 1 5
1: 2 3 | 3 2
2: 4 4 | 5 5
3: 4 5 | 5 4
4: \"a\"
5: \"b\"

ababbb
bababa
abbbab
aaabbb
aaaabbb
";

    #[test]
    fn part_a_example() {
        let (rules, messages) = parse(EXAMPLE);
        assert_eq!(count_matches(&rules, &messages), 2);
    }

    #[test]
    fn part_b_example() {
        // Statement's part-two example: 3 matches before, 12 after the update.
        let example = "\
42: 9 14 | 10 1
9: 14 27 | 1 26
10: 23 14 | 28 1
1: \"a\"
11: 42 31
5: 1 14 | 15 1
19: 14 1 | 14 14
12: 24 14 | 19 1
16: 15 1 | 14 14
31: 14 17 | 1 13
6: 14 14 | 1 14
2: 1 24 | 14 4
0: 8 11
13: 14 3 | 1 12
15: 1 | 14
17: 14 2 | 1 7
23: 25 1 | 22 14
28: 16 1
4: 1 1
20: 14 14 | 1 15
3: 5 14 | 16 1
27: 1 6 | 14 18
14: \"b\"
21: 14 1 | 1 14
25: 1 1 | 1 14
22: 14 14
8: 42
26: 14 22 | 1 20
18: 15 15
7: 14 5 | 1 21
24: 14 1

abbbbbabbbaaaababbaabbbbabababbbabbbbbbabaaaa
bbabbbbaabaabba
babbbbaabbbbbabbbbbbaabaaabaaa
aaabbbbbbaaaabaababaabababbabaaabbababababaaa
bbbbbbbaaaabbbbaaabbabaaa
bbbababbbbaaaaaaaabbababaaababaabab
ababaaaaaabaaab
ababaaaaabbbaba
baabbaaaabbaaaababbaababb
abbbbabbbbaaaababbbbbbaaaababb
aaaaabbaabaaaaababaa
aaaabbaaaabbaaa
aaaabbaabbaaaaaaabbbabbbaaabbaabaaa
babaaabbbaaabaababbaabababaaab
aabbbbbaabbbaaaaaabbbbbababaaaaabbaaabba
";
        let (rules, messages) = parse(example);
        assert_eq!(count_matches(&rules, &messages), 3);
        let mut rules2 = rules.clone();
        rules2.insert(8, Rule::Seq(vec![vec![42], vec![42, 8]]));
        rules2.insert(11, Rule::Seq(vec![vec![42, 31], vec![42, 11, 31]]));
        assert_eq!(count_matches(&rules2, &messages), 12);
    }
}