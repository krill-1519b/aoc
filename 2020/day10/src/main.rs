use std::fs;
use std::path::Path;

fn parse(input: &str) -> Vec<i64> {
    let mut v: Vec<i64> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().parse().unwrap())
        .collect();
    v.sort_unstable();
    v
}

/// Part A: (#1-jolt differences) * (#3-jolt differences) over the full chain
/// (outlet 0 .. device max+3).
fn jolt_product(adapters: &[i64]) -> i64 {
    let mut chain = vec![0];
    chain.extend_from_slice(adapters);
    chain.push(adapters.last().unwrap() + 3);
    let mut ones = 0;
    let mut threes = 0;
    for w in chain.windows(2) {
        match w[1] - w[0] {
            1 => ones += 1,
            3 => threes += 1,
            _ => {}
        }
    }
    ones * threes
}

/// Part B: number of distinct ways to arrange all adapters validly.
/// DP over sorted joltages: ways[j] = sum of ways[k] for k in j-3..j that are present.
fn distinct_arrangements(adapters: &[i64]) -> i64 {
    let chain: Vec<i64> = {
        let mut c = vec![0];
        c.extend_from_slice(adapters);
        c.push(adapters.last().unwrap() + 3);
        c
    };
    let n = chain.len();
    let mut ways = vec![0i64; n];
    ways[0] = 1;
    for j in 1..n {
        for k in (j.saturating_sub(3)..j).rev() {
            if chain[j] - chain[k] <= 3 {
                ways[j] += ways[k];
            }
        }
    }
    ways[n - 1]
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let adapters = parse(&input);
    println!("Part A (1-jolt * 3-jolt differences) : {}", jolt_product(&adapters));
    println!("Part B (distinct valid arrangements) : {}", distinct_arrangements(&adapters));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_SMALL: &str = "16\n10\n15\n5\n1\n11\n7\n19\n6\n12\n4\n";
    const EXAMPLE_LARGE: &str = "\
28
33
18
42
31
14
46
20
48
47
24
23
49
45
19
38
39
11
1
32
25
35
8
17
7
9
4
2
34
10
3
";

    #[test]
    fn part_a_examples() {
        // Statement: small example 7*5 = 35; large example 22*10 = 220.
        assert_eq!(jolt_product(&parse(EXAMPLE_SMALL)), 35);
        assert_eq!(jolt_product(&parse(EXAMPLE_LARGE)), 220);
    }

    #[test]
    fn part_b_examples() {
        // Statement: small example has 8 arrangements, large has 19208.
        assert_eq!(distinct_arrangements(&parse(EXAMPLE_SMALL)), 8);
        assert_eq!(distinct_arrangements(&parse(EXAMPLE_LARGE)), 19208);
    }
}