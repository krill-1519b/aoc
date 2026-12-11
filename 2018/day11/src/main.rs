use std::env;
use std::fs;

/// Power level of the fuel cell at (x, y) for the given serial number.
fn power(x: i32, y: i32, serial: i32) -> i32 {
    let rack = x + 10;
    let mut lvl = rack * y + serial;
    lvl *= rack;
    (lvl / 100) % 10 - 5
}

/// Full 300x300 grid of power levels, indexed [x][y] with both 1..=300.
fn grid(serial: i32) -> Vec<Vec<i32>> {
    let mut g = vec![vec![0i32; 301]; 301];
    for x in 1..=300 {
        for y in 1..=300 {
            g[x as usize][y as usize] = power(x, y, serial);
        }
    }
    g
}

/// Top-left (x, y) and total power of the largest-power 3x3 square that fits
/// entirely in the 300x300 grid. Scanned row-major; first maximum wins ties.
fn best_3x3(serial: i32) -> ((i32, i32), i32) {
    let g = grid(serial);
    let mut best = (i32::MIN, (0, 0));
    for x in 1..=298 {
        for y in 1..=298 {
            let mut total = 0;
            for dx in 0..3 {
                for dy in 0..3 {
                    total += g[(x + dx) as usize][(y + dy) as usize];
                }
            }
            if total > best.0 {
                best = (total, (x, y));
            }
        }
    }
    (best.1, best.0)
}

/// Part B: best square of ANY size 1..=300 via 2-D prefix sums.
/// Returns ((top-left x, y), size, total power); first maximum wins ties.
fn best_square(serial: i32) -> ((i32, i32), i32, i64) {
    // P[i][j] = total power of cells (1..i, 1..j); sized for x+n/y+n up to 301.
    let mut p = vec![vec![0i64; 302]; 302];
    for i in 1..=300 {
        for j in 1..=300 {
            p[i][j] = p[i - 1][j] + p[i][j - 1] - p[i - 1][j - 1] + power(i as i32, j as i32, serial) as i64;
        }
    }
    let mut best = (i64::MIN, (0, 0), 0);
    for n in 1..=300 {
        for x in 1..=(301 - n) {
            for y in 1..=(301 - n) {
                // Square covers cells x..x+n-1, y..y+n-1; P[a][b] sums 1..a x 1..b.
                let total = p[x + n - 1][y + n - 1] - p[x - 1][y + n - 1]
                    - p[x + n - 1][y - 1] + p[x - 1][y - 1];
                if total > best.0 {
                    best = (total, (x as i32, y as i32), n as i32);
                }
            }
        }
    }
    (best.1, best.2, best.0)
}

fn parse_serial(input: &str) -> i32 {
    input.trim().parse().expect("serial number")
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
    let serial = parse_serial(&load_input());
    let ((x, y), total) = best_3x3(serial);
    println!("Part A (top-left X,Y): {},{} (total power {})", x, y, total);
    let ((bx, by), size, btotal) = best_square(serial);
    println!(
        "Part B (X,Y,size): {},{},{} (total power {})",
        bx, by, size, btotal
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_power_levels() {
        // Worked derivation from the statement.
        assert_eq!(power(3, 5, 8), 4);
        assert_eq!(power(122, 79, 57), -5);
        assert_eq!(power(217, 196, 39), 0);
        assert_eq!(power(101, 153, 71), 4);
    }

    #[test]
    fn example_best_squares() {
        assert_eq!(best_3x3(18), ((33, 45), 29));
        assert_eq!(best_3x3(42), ((21, 61), 30));
    }

    #[test]
    fn example_best_any_size() {
        assert_eq!(best_square(18), ((90, 269), 16, 113));
        assert_eq!(best_square(42), ((232, 251), 12, 119));
    }
}