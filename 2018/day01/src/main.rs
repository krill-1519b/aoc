use std::env;
use std::fs;

/// One signed change per line, e.g. "+6", "-15".
fn changes(input: &str) -> impl Iterator<Item = i64> + '_ {
    input.lines().filter_map(|l| l.trim().parse::<i64>().ok())
}

/// Part A: start at frequency 0, apply every change; where do we end up?
fn final_frequency(input: &str) -> i64 {
    changes(input).sum()
}

/// Part B: loop the change list forever; first frequency reached twice.
/// The starting frequency 0 counts as reached once.
fn first_duplicate(input: &str) -> Option<i64> {
    use std::collections::HashSet;
    let cs: Vec<i64> = changes(input).collect();
    let mut seen = HashSet::new();
    seen.insert(0);
    let mut freq = 0;
    loop {
        for &c in &cs {
            freq += c;
            if !seen.insert(freq) {
                return Some(freq);
            }
        }
    }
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
    println!("Part A (final frequency): {}", final_frequency(&input));
    match first_duplicate(&input) {
        Some(f) => println!("Part B (first duplicate frequency): {f}"),
        None => println!("Part B (first duplicate frequency): none"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_final_frequencies() {
        assert_eq!(final_frequency("+1\n-2\n+3\n+1"), 3);
        assert_eq!(final_frequency("+1\n+1\n+1"), 3);
        assert_eq!(final_frequency("+1\n+1\n-2"), 0);
        assert_eq!(final_frequency("-1\n-2\n-3"), -6);
    }

    #[test]
    fn example_first_duplicates() {
        assert_eq!(first_duplicate("+1\n-2\n+3\n+1"), Some(2));
        assert_eq!(first_duplicate("+1\n-1"), Some(0));
        assert_eq!(first_duplicate("+3\n+3\n+4\n-2\n-4"), Some(10));
        assert_eq!(first_duplicate("-6\n+3\n+8\n+5\n-6"), Some(5));
        assert_eq!(first_duplicate("+7\n+7\n-2\n-7\n-4"), Some(14));
    }
}