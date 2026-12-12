use std::env;
use std::fs;

/// Counts constellations: groups of 4D points linked when manhattan distance
/// <= 3 (transitively). Every point belongs to exactly one constellation.
fn count_constellations(input: &str) -> usize {
    let pts = parse(input);
    let n = pts.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut Vec<usize>, mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for i in 0..n {
        for j in (i + 1)..n {
            let d: i64 = (0..4).map(|k| (pts[i][k] - pts[j][k]).abs() as i64).sum();
            if d <= 3 {
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                if ri != rj {
                    parent[ri] = rj;
                }
            }
        }
    }
    (0..n).filter(|&i| find(&mut parent, i) == i).count()
}

fn parse(input: &str) -> Vec<[i64; 4]> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let mut it = l.split(',').map(|v| v.trim().parse::<i64>().expect("coord"));
            [
                it.next().expect("x"),
                it.next().expect("y"),
                it.next().expect("z"),
                it.next().expect("w"),
            ]
        })
        .collect()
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
    println!("Part A (constellations): {}", count_constellations(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_example_one() {
        // First six points chain together; 9/12 form their own pair -> 2.
        assert_eq!(
            count_constellations("0,0,0,0\n3,0,0,0\n0,3,0,0\n0,0,3,0\n0,0,0,3\n0,0,0,6\n9,0,0,0\n12,0,0,0\n"),
            2
        );
    }

    #[test]
    fn statement_example_two() {
        assert_eq!(
            count_constellations("-1,2,2,0\n0,0,2,-2\n0,0,0,-2\n-1,2,0,0\n-2,-2,-2,2\n3,0,2,-1\n-1,3,2,2\n-1,0,-1,0\n0,2,1,-2\n3,0,0,0\n"),
            4
        );
    }

    #[test]
    fn statement_example_three() {
        assert_eq!(
            count_constellations("1,-1,0,1\n2,0,-1,0\n3,2,-1,0\n0,0,3,1\n0,0,-1,-1\n2,3,-2,0\n-2,2,0,0\n2,-2,0,-1\n1,-1,0,-1\n3,2,0,2\n"),
            3
        );
    }

    #[test]
    fn statement_example_four() {
        assert_eq!(
            count_constellations("1,-1,-1,-2\n-2,-2,0,1\n0,2,1,3\n-2,3,-2,1\n0,2,3,-2\n-1,-1,1,-2\n0,-2,-1,0\n-2,2,3,-1\n1,2,2,0\n-1,-2,0,-2\n"),
            8
        );
    }
}