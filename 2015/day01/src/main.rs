use std::env;
use std::fs;

/// Santa's instructions: '(' climb one floor, ')' descend one floor.
fn directions(input: &str) -> impl Iterator<Item = i32> + '_ {
    input
        .chars()
        .filter(|c| *c == '(' || *c == ')')
        .map(|c| if c == '(' { 1 } else { -1 })
}

/// Part A: starting at floor 0, what floor does Santa end up on?
fn final_floor(input: &str) -> i32 {
    directions(input).sum()
}

/// Part B: 1-based index of the first instruction that puts Santa in the basement.
fn basement_at(input: &str) -> Option<usize> {
    let mut depth: i32 = 0;
    directions(input)
        .enumerate()
        .find_map(|(i, d)| {
            depth += d;
            (depth < 0).then_some(i + 1)
        })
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
    println!("Part A (final floor): {}", final_floor(&input));
    match basement_at(&input) {
        Some(i) => println!("Part B (basement at): {i}"),
        None => println!("Part B (basement at): never descends"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_final_floors() {
        assert_eq!(final_floor("(())"), 0);
        assert_eq!(final_floor("((("), 3);
        assert_eq!(final_floor(")(("), 1);
        assert_eq!(final_floor("()))"), -2);
        assert_eq!(final_floor("()()()("), 1);
    }

    #[test]
    fn example_basement_positions() {
        assert_eq!(basement_at(")"), Some(1));
        assert_eq!(basement_at("())"), Some(3));
        assert_eq!(basement_at(")()()),)"), Some(1));
        assert_eq!(basement_at("(()("), None);
        assert_eq!(basement_at("()()"), None);
    }
}