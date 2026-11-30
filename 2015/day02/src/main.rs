//! AoC 2015 Day 2 — "I Was Told There Would Be No Math"
//!
//! Part A: wrapping paper = surface area + area of the smallest side.
//! Part B: ribbon = perimeter of the tightest wrap + bow volume. (Statement
//! fetched after Part A acceptance.)

fn dims(line: &str) -> Option<(i64, i64, i64)> {
    let parts: Vec<&str> = line.split('x').collect();
    if parts.len() != 3 {
        return None;
    }
    let l: i64 = parts[0].trim().parse().ok()?;
    let w: i64 = parts[1].trim().parse().ok()?;
    let h: i64 = parts[2].trim().parse().ok()?;
    if l < 1 || w < 1 || h < 1 {
        return None;
    }
    Some((l, w, h))
}

/// Surface area plus the smallest side as slack.
fn paper_for(l: i64, w: i64, h: i64) -> i64 {
    let faces = [l * w, w * h, h * l];
    2 * (faces[0] + faces[1] + faces[2]) + faces.iter().min().copied().unwrap_or(0)
}

/// Ribbon around the two shortest dimensions, plus a bow equal to the volume.
fn ribbon_for(l: i64, w: i64, h: i64) -> i64 {
    let mut s = [l, w, h];
    s.sort_unstable();
    2 * (s[0] + s[1]) + l * w * h
}

pub fn total_paper(input: &str) -> i64 {
    input
        .lines()
        .filter_map(|line| dims(line))
        .map(|(l, w, h)| paper_for(l, w, h))
        .sum()
}

pub fn total_ribbon(input: &str) -> i64 {
    input
        .lines()
        .filter_map(|line| dims(line))
        .map(|(l, w, h)| ribbon_for(l, w, h))
        .sum()
}

fn main() {
    let path = std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir");
    println!("Part A (paper): {}", total_paper(&path));
    println!("Part B (ribbon): {}", total_ribbon(&path));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_papers() {
        assert_eq!(paper_for(2, 3, 4), 58); // 2*6+2*12+2*8=52 + 6 slack
        assert_eq!(paper_for(1, 1, 10), 43); // 2*1+2*10+2*10=42 + 1 slack
    }

    #[test]
    fn totals_parse_lines() {
        assert_eq!(total_paper("2x3x4\n1x1x10"), 58 + 43);
        assert_eq!(total_ribbon("2x3x4\n1x1x10"), 34 + 14);
    }
}