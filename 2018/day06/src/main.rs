use std::env;
use std::fs;

#[derive(Clone, Copy, Debug)]
struct Pt {
    x: i64,
    y: i64,
}

/// Parse "262, 196" lines into points.
fn parse_points(input: &str) -> Vec<Pt> {
    input
        .lines()
        .filter_map(|l| {
            let (xs, ys) = l.split_once(',')?;
            Some(Pt {
                x: xs.trim().parse().ok()?,
                y: ys.trim().parse().ok()?,
            })
        })
        .collect()
}

/// For each point: how many grid locations it uniquely owns (Manhattan, ties excluded),
/// and whether its region is infinite (it owns a cell on the explored-grid perimeter).
/// The explored grid is the points' bounding box expanded by a margin larger than any
/// possible finite-region reach, so every infinite region is guaranteed to touch the
/// perimeter and every finite region is fully contained inside.
fn areas(points: &[Pt]) -> Vec<(usize, bool)> {
    let min_x = points.iter().map(|p| p.x).min().unwrap();
    let max_x = points.iter().map(|p| p.x).max().unwrap();
    let min_y = points.iter().map(|p| p.y).min().unwrap();
    let max_y = points.iter().map(|p| p.y).max().unwrap();
    let margin = (max_x - min_x + max_y - min_y + 10) as i64;
    let x0 = min_x - margin;
    let x1 = max_x + margin;
    let y0 = min_y - margin;
    let y1 = max_y + margin;

    let mut counts = vec![0usize; points.len()];
    let mut infinite = vec![false; points.len()];
    for y in y0..=y1 {
        for x in x0..=x1 {
            let mut best = usize::MAX;
            let mut best_d = i64::MAX;
            let mut tied = false;
            for (i, p) in points.iter().enumerate() {
                let d = (x - p.x).abs() + (y - p.y).abs();
                if d < best_d {
                    best_d = d;
                    best = i;
                    tied = false;
                } else if d == best_d {
                    tied = true;
                }
            }
            if !tied && best != usize::MAX {
                counts[best] += 1;
                if x == x0 || x == x1 || y == y0 || y == y1 {
                    infinite[best] = true;
                }
            }
        }
    }
    counts.iter().zip(infinite.iter()).map(|(&c, &i)| (c, i)).collect()
}

/// Part A: size of the largest area that isn't infinite.
fn largest_finite_area(points: &[Pt]) -> Option<usize> {
    areas(points)
        .into_iter()
        .filter(|(_, inf)| !inf)
        .map(|(c, _)| c)
        .max()
}

/// Part B: number of integer locations whose total Manhattan distance to all
/// points is < limit. The total splits into an x-term and a y-term, so sum
/// per-axis once and combine. Any qualifying location lies within limit/n
/// steps of the bounding box on each axis (each axis-term alone grows at
/// least n per step outward), so that padded range is exhaustive.
fn region_size(points: &[Pt], limit: i64) -> usize {
    let n = points.len() as i64;
    let k = limit / n + 2;
    let min_x = points.iter().map(|p| p.x).min().unwrap();
    let max_x = points.iter().map(|p| p.x).max().unwrap();
    let min_y = points.iter().map(|p| p.y).min().unwrap();
    let max_y = points.iter().map(|p| p.y).max().unwrap();
    let gx: Vec<i64> = (min_x - k..=max_x + k)
        .map(|x| points.iter().map(|p| (x - p.x).abs()).sum())
        .collect();
    let gy: Vec<i64> = (min_y - k..=max_y + k)
        .map(|y| points.iter().map(|p| (y - p.y).abs()).sum())
        .collect();
    let mut count = 0usize;
    for &gxv in &gx {
        for &gyv in &gy {
            if gxv + gyv < limit {
                count += 1;
            }
        }
    }
    count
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
    let points = parse_points(&input);
    match largest_finite_area(&points) {
        Some(a) => println!("Part A (largest finite area): {a}"),
        None => println!("Part A (largest finite area): none"),
    }
    println!(
        "Part B (region size < 10000): {}",
        region_size(&points, 10000)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_largest_finite_area() {
        let pts = parse_points("1, 1\n1, 6\n8, 3\n3, 4\n5, 5\n8, 9");
        let a = areas(&pts);
        // Statement: D (index 3) = 9, E (index 4) = 17; A,B,C,F infinite. Largest finite = 17.
        assert_eq!(a[3], (9, false));
        assert_eq!(a[4], (17, false));
        assert!(a[0].1 && a[1].1 && a[2].1 && a[5].1);
        assert_eq!(largest_finite_area(&pts), Some(17));
    }

    #[test]
    fn example_region_size() {
        let pts = parse_points("1, 1\n1, 6\n8, 3\n3, 4\n5, 5\n8, 9");
        assert_eq!(region_size(&pts, 32), 16);
    }
}