use std::env;
use std::fs;

#[derive(Clone, Copy, Debug)]
struct Claim {
    id: u32,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
}

/// Parse lines like `#123 @ 3,2: 5x4`.
fn parse_claims(input: &str) -> Vec<Claim> {
    input
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let hash = line.find('#')?;
            let at = line.find('@')?;
            let colon = line.find(':')?;
            let x = line.find('x')?;
            let id: u32 = line[hash + 1..at].trim().parse().ok()?;
            let coords = &line[at + 1..colon];
            let (ls, ts) = coords.split_once(',')?;
            let left: usize = ls.trim().parse().ok()?;
            let top: usize = ts.trim().parse().ok()?;
            let width: usize = line[colon + 1..x].trim().parse().ok()?;
            let height: usize = line[x + 1..].trim().parse().ok()?;
            Some(Claim { id, left, top, width, height })
        })
        .collect()
}

/// Grid of coverage counts sized to the claims' bounding box.
fn coverage_grid(claims: &[Claim]) -> (Vec<u32>, usize, usize) {
    let mut max_right = 0usize;
    let mut max_bottom = 0usize;
    for c in claims {
        max_right = max_right.max(c.left + c.width);
        max_bottom = max_bottom.max(c.top + c.height);
    }
    let w = max_right;
    let h = max_bottom;
    let mut grid = vec![0u32; w * h];
    for c in claims {
        for y in c.top..c.top + c.height {
            for x in c.left..c.left + c.width {
                grid[y * w + x] += 1;
            }
        }
    }
    (grid, w, h)
}

/// Part A: square inches covered by two or more claims.
fn overlapping_inches(claims: &[Claim]) -> usize {
    let (grid, w, _h) = coverage_grid(claims);
    grid.iter().filter(|&&v| v >= 2).count()
}

/// Part B: id of the claim whose rectangle overlaps nothing else.
fn non_overlapping_id(claims: &[Claim]) -> Option<u32> {
    let (grid, w, _h) = coverage_grid(claims);
    for c in claims {
        let alone = (c.top..c.top + c.height).all(|y| {
            (c.left..c.left + c.width).all(|x| grid[y * w + x] == 1)
        });
        if alone {
            return Some(c.id);
        }
    }
    None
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
    let claims = parse_claims(&input);
    println!("Part A (overlapping sq inches): {}", overlapping_inches(&claims));
    match non_overlapping_id(&claims) {
        Some(id) => println!("Part B (non-overlapping claim): #{id}"),
        None => println!("Part B (non-overlapping claim): none"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_overlap_and_alone() {
        // From the statement: four inches claimed by both 1 and 2; claim 3 overlaps nothing.
        let ex = parse_claims("#1 @ 1,3: 4x4\n#2 @ 3,1: 4x4\n#3 @ 5,5: 2x2");
        assert_eq!(overlapping_inches(&ex), 4);
        assert_eq!(non_overlapping_id(&ex), Some(3));
    }
}