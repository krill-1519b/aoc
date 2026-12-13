use std::fs;

/// Fuel needed to hold a module of given mass: mass/3 rounded down, minus 2.
fn fuel_for(mass: i64) -> i64 {
    mass / 3 - 2
}

fn total_fuel(input: &str) -> i64 {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| fuel_for(l.trim().parse().expect("mass")))
        .sum()
}

/// Fuel for a module including the fuel-of-fuel chain: repeat until the
/// next fuel requirement is zero or negative.
fn full_fuel_for(mass: i64) -> i64 {
    let mut total = 0;
    let mut m = mass;
    loop {
        let f = fuel_for(m);
        if f <= 0 {
            return total;
        }
        total += f;
        m = f;
    }
}

fn total_full_fuel(input: &str) -> i64 {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| full_fuel_for(l.trim().parse().expect("mass")))
        .sum()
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
    println!("Part A (total fuel): {}", total_fuel(&input));
    println!(
        "Part B (fuel including fuel): {}",
        total_full_fuel(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples() {
        // From the live 2019 Day 1 statement.
        assert_eq!(fuel_for(12), 2);
        assert_eq!(fuel_for(14), 2);
        assert_eq!(fuel_for(1969), 654);
        assert_eq!(fuel_for(100756), 33583);
    }

    #[test]
    fn part_two_statement_examples() {
        // From the live 2019 Day 1 Part Two statement.
        assert_eq!(full_fuel_for(14), 2);
        assert_eq!(full_fuel_for(1969), 966);
        assert_eq!(full_fuel_for(100756), 50346);
    }
}