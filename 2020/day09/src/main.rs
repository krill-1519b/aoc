use std::fs;
use std::path::Path;

fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().parse().unwrap())
        .collect()
}

/// Part A: first number (after the preamble) that is not the sum of two of
/// the previous `preamble` numbers (two different positions).
fn first_invalid(numbers: &[i64], preamble: usize) -> Option<i64> {
    for (i, &n) in numbers.iter().enumerate().skip(preamble) {
        let window = &numbers[i - preamble..i];
        let valid = window
            .iter()
            .enumerate()
            .any(|(a, &x)| window[a + 1..].contains(&(n - x)));
        if !valid {
            return Some(n);
        }
    }
    None
}

/// Part B: contiguous set summing to the invalid number; min + max of it.
fn contiguous_sum(numbers: &[i64], target: i64) -> Option<i64> {
    for start in 0..numbers.len() {
        let mut sum = 0;
        for end in start..numbers.len() {
            sum += numbers[end];
            if sum == target {
                let slice = &numbers[start..=end];
                return Some(slice.iter().min().unwrap() + slice.iter().max().unwrap());
            }
            if sum > target {
                break;
            }
        }
    }
    None
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let numbers = parse(&input);
    let invalid = first_invalid(&numbers, 25).expect("no invalid number");
    println!("Part A (first invalid number) : {}", invalid);
    let encryption = contiguous_sum(&numbers, invalid).expect("no contiguous set");
    println!("Part B (min + max of weakness) : {}", encryption);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
35
20
15
25
47
40
62
55
65
95
102
117
150
182
127
219
299
277
309
576
";

    #[test]
    fn part_a_example() {
        assert_eq!(first_invalid(&parse(EXAMPLE), 5), Some(127));
    }

    #[test]
    fn part_b_example() {
        // Statement: 127 = 15+25+47+40; min 15 + max 47 = 62.
        let numbers = parse(EXAMPLE);
        assert_eq!(contiguous_sum(&numbers, 127), Some(62));
    }
}