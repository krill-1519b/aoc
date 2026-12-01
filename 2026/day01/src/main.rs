use std::collections::HashMap;
use std::env;
use std::fs;

fn runs(input: &str) -> impl Iterator<Item = i64> + '_ {
    input.split_whitespace().map(|t| t.parse::<i64>().unwrap())
}

/// Count maximal adjacent runs per ID (repeated identical lines collapse into one vote).
fn run_counts(input: &str) -> HashMap<i64, i64> {
    let mut counts = HashMap::new();
    let mut last: Option<i64> = None;
    for id in runs(input) {
        if Some(id) == last {
            continue;
        }
        *counts.entry(id).or_insert(0) += 1;
        last = Some(id);
    }
    counts
}

/// Occurrences of each ID in the list.
fn counts(input: &str) -> HashMap<i64, i64> {
    let mut c = HashMap::new();
    for id in runs(input) {
        *c.entry(id).or_insert(0) += 1;
    }
    c
}

/// Product of up to `n` IDs with the fewest occurrences (ties broken by smaller ID).
fn least_product(counts: &HashMap<i64, i64>, n: usize) -> i128 {
    let mut ranked: Vec<(i64, i64)> =
        counts.iter().map(|(&id, &c)| (c, id)).collect();
    ranked.sort();
    ranked.iter().take(n).map(|&(_, id)| id as i128).product()
}

/// Part A: product of the three most common IDs under run counting.
fn top_three_product(input: &str) -> i128 {
    let mut ranked: Vec<(i64, i64)> =
        run_counts(input).into_iter().map(|(id, c)| (c, id)).collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.iter().take(3).map(|&(_, id)| id as i128).product()
}

/// Part B: product of the three least common IDs in the list.
fn least_three_product(input: &str) -> i128 {
    least_product(&counts(input), 3)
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
    let input = load_input();
    println!("Part A (three most common IDs' product): {}", top_three_product(&input));
    println!("Part B (three least common IDs' product): {}", least_three_product(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_example() {
        let input = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
        assert_eq!(top_three_product(input), 186276);
    }

    #[test]
    fn runs_collapse_repeated_lines() {
        assert_eq!(run_counts("9\n9\n9\n4\n9"), HashMap::from([(9, 2), (4, 1)]));
    }

    #[test]
    fn statement_example_least() {
        let input = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
        assert_eq!(least_three_product(input), 193050);
    }

    #[test]
    fn fewer_than_three_distinct_ids() {
        assert_eq!(top_three_product("7\n7\n7"), 7);
    }
}