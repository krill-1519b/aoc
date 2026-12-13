use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn parse(input: &str) -> Vec<i64> {
    input.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().parse().unwrap()).collect()
}

/// Part A: the two entries that sum to 2020, multiplied.
fn two_sum_product(entries: &[i64]) -> i64 {
    let mut seen: HashSet<i64> = HashSet::new();
    for &e in entries {
        if let Some(&other) = seen.get(&(2020 - e)) {
            return other * e;
        }
        seen.insert(e);
    }
    panic!("no pair found");
}

/// Part B: the three entries that sum to 2020, multiplied.
fn three_sum_product(entries: &[i64]) -> i64 {
    for (i, &a) in entries.iter().enumerate() {
        let mut seen: HashSet<i64> = HashSet::new();
        for &b in &entries[i + 1..] {
            if let Some(&c) = seen.get(&(2020 - a - b)) {
                return a * b * c;
            }
            seen.insert(b);
        }
    }
    panic!("no triple found");
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let entries = parse(&input);
    println!("Part A (two entries summing to 2020, product) : {}", two_sum_product(&entries));
    println!("Part B (three entries summing to 2020, product) : {}", three_sum_product(&entries));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1721\n979\n366\n299\n675\n1456\n";

    #[test]
    fn part_a_example() {
        assert_eq!(two_sum_product(&parse(EXAMPLE)), 514579);
    }

    #[test]
    fn part_b_example() {
        // Statement adds 2020 to the example list for part two:
        // 1721 + 299 = 2020 already; part two's example uses the same list.
        // 979 + 366 + 675 = 2020 -> 979 * 366 * 675 = 241861950
        assert_eq!(three_sum_product(&parse(EXAMPLE)), 241861950);
    }
}