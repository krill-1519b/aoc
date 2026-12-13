use std::fs;

/// Six-digit number whose digits never decrease left-to-right and which
/// contains at least one pair of adjacent equal digits.
fn is_password(n: u32) -> bool {
    let d: Vec<u32> = n.to_string().chars().map(|c| c.to_digit(10).unwrap()).collect();
    if d.len() != 6 {
        return false;
    }
    let mut has_double = false;
    for w in d.windows(2) {
        if w[0] > w[1] {
            return false;
        }
        if w[0] == w[1] {
            has_double = true;
        }
    }
    has_double
}

fn count_passwords(input: &str) -> u32 {
    let line = input.trim();
    let (lo, hi) = line.split_once('-').expect("range");
    let lo: u32 = lo.parse().expect("lo");
    let hi: u32 = hi.parse().expect("hi");
    (lo..=hi).filter(|n| is_password(*n)).count() as u32
}

/// Like `is_password`, but the doubled pair must not be part of a larger
/// run of equal digits (exactly-two-only).
fn is_password_strict(n: u32) -> bool {
    let d: Vec<u32> = n.to_string().chars().map(|c| c.to_digit(10).unwrap()).collect();
    if d.len() != 6 {
        return false;
    }
    let mut runs: Vec<usize> = Vec::new();
    let mut cur = 1;
    for w in d.windows(2) {
        if w[0] > w[1] {
            return false;
        }
        if w[0] == w[1] {
            cur += 1;
        } else {
            runs.push(cur);
            cur = 1;
        }
    }
    runs.push(cur);
    runs.contains(&2)
}

fn count_passwords_strict(input: &str) -> u32 {
    let line = input.trim();
    let (lo, hi) = line.split_once('-').expect("range");
    let lo: u32 = lo.parse().expect("lo");
    let hi: u32 = hi.parse().expect("hi");
    (lo..=hi).filter(|n| is_password_strict(*n)).count() as u32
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
    println!("Part A (valid passwords): {}", count_passwords(&input));
    println!(
        "Part B (exact-double passwords): {}",
        count_passwords_strict(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples() {
        // From the live 2019 Day 4 statement.
        assert!(is_password(111111)); // double 11, never decreases
        assert!(!is_password(223450)); // decreasing pair 50
        assert!(!is_password(123789)); // no double
    }

    #[test]
    fn part_two_statement_examples() {
        // From the live 2019 Day 4 Part Two statement.
        assert!(is_password_strict(112233));
        assert!(!is_password_strict(123444)); // 444 is a larger group
        assert!(is_password_strict(111122)); // 111 may repeat; 22 is exact
    }
}