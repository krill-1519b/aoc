use std::env;
use std::fs;

/// Parse the number list into space-separated usizes.
fn parse_nums(input: &str) -> Vec<usize> {
    input.split_whitespace().filter_map(|t| t.parse().ok()).collect()
}

/// Recursively sum every metadata entry in the node rooted at `pos`.
/// Returns the index just past the node.
fn sum_metadata(nums: &[usize], pos: &mut usize) -> usize {
    let child_count = nums[*pos];
    let meta_count = nums[*pos + 1];
    *pos += 2;
    let mut sum = 0;
    for _ in 0..child_count {
        sum += sum_metadata(nums, pos);
    }
    for _ in 0..meta_count {
        sum += nums[*pos];
        *pos += 1;
    }
    sum
}

/// Part A: sum of all metadata entries.
fn metadata_sum(nums: &[usize]) -> usize {
    let mut pos = 0;
    sum_metadata(nums, &mut pos)
}

/// Build the tree rooted at `pos`, returning the root's value. Values are
/// computed bottom-up exactly once per node: a leaf's value is the sum of its
/// metadata; an internal node's value sums the values of the children its
/// metadata indexes (1-based, out-of-range and 0 skipped, repeats counted).
fn root_value(nums: &[usize], pos: &mut usize) -> usize {
    let child_count = nums[*pos];
    let meta_count = nums[*pos + 1];
    *pos += 2;
    let mut child_values = Vec::with_capacity(child_count);
    for _ in 0..child_count {
        child_values.push(root_value(nums, pos));
    }
    let meta = &nums[*pos..*pos + meta_count];
    *pos += meta_count;
    if child_count == 0 {
        meta.iter().sum()
    } else {
        meta.iter()
            .filter_map(|&m| m.checked_sub(1).and_then(|i| child_values.get(i).copied()))
            .sum()
    }
}

/// Part B: value of the root node.
fn root_node_value(nums: &[usize]) -> usize {
    let mut pos = 0;
    root_value(nums, &mut pos)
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
    let nums = parse_nums(&input);
    println!("Part A (metadata sum): {}", metadata_sum(&nums));
    println!("Part B (root node value): {}", root_node_value(&nums));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_metadata_sum() {
        let nums = parse_nums("2 3 0 3 10 11 12 1 1 0 1 99 2 1 1 2");
        assert_eq!(metadata_sum(&nums), 138);
    }

    #[test]
    fn example_root_node_value() {
        let nums = parse_nums("2 3 0 3 10 11 12 1 1 0 1 99 2 1 1 2");
        assert_eq!(root_node_value(&nums), 66);
    }
}