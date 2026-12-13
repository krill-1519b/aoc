use std::collections::HashMap;
use std::fs;
use std::path::Path;

enum Line {
    Mask(String),
    Mem { addr: u64, value: u64 },
}

fn parse(input: &str) -> Vec<Line> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let l = l.trim();
            if let Some(mask) = l.strip_prefix("mask = ") {
                Line::Mask(mask.to_string())
            } else {
                let (addr, value) = l.split_once("] = ").unwrap();
                let addr: u64 = addr[4..].parse().unwrap();
                let value: u64 = value.parse().unwrap();
                Line::Mem { addr, value }
            }
        })
        .collect()
}

/// Apply a 36-bit mask to a value: '0'->0, '1'->1, 'X' keeps the bit.
fn apply_mask_value(mask: &str, value: u64) -> u64 {
    let mut out = value;
    for (i, c) in mask.chars().rev().enumerate() {
        let bit = 1u64 << i;
        match c {
            '0' => out &= !bit,
            '1' => out |= bit,
            _ => {}
        }
    }
    out
}

/// Part A: sum of memory after applying the mask to values.
fn sum_values(lines: &[Line]) -> u64 {
    let mut mem: HashMap<u64, u64> = HashMap::new();
    let mut mask = String::new();
    for line in lines {
        match line {
            Line::Mask(m) => mask = m.clone(),
            Line::Mem { addr, value } => {
                mem.insert(*addr, apply_mask_value(&mask, *value));
            }
        }
    }
    mem.values().sum()
}

/// Expand a version-2 mask over an address: '0' leaves the bit unchanged,
/// '1' forces it to 1, 'X' floats (all combinations).
/// Returns every possible resulting address.
fn expand_addresses(mask: &str, addr: u64) -> Vec<u64> {
    let mut floats: Vec<usize> = Vec::new();
    let mut base = addr;
    for (i, c) in mask.chars().rev().enumerate() {
        match c {
            '0' => {} // unchanged
            '1' => base |= 1u64 << i,
            _ => {
                base &= !(1u64 << i); // X floats: start from 0, then try both
                floats.push(i);
            }
        }
    }
    let n = 1u64 << floats.len();
    (0..n)
        .map(|combo| {
            let mut a = base;
            for (k, &i) in floats.iter().enumerate() {
                if combo & (1u64 << k) != 0 {
                    a |= 1u64 << i;
                }
            }
            a
        })
        .collect()
}

/// Part B: mask applies to the address; X addresses float.
fn sum_values_floating(lines: &[Line]) -> u64 {
    let mut mem: HashMap<u64, u64> = HashMap::new();
    let mut mask = String::new();
    for line in lines {
        match line {
            Line::Mask(m) => mask = m.clone(),
            Line::Mem { addr, value } => {
                for a in expand_addresses(&mask, *addr) {
                    mem.insert(a, *value);
                }
            }
        }
    }
    mem.values().sum()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let lines = parse(&input);
    println!("Part A (sum of memory, value mask) : {}", sum_values(&lines));
    println!("Part B (sum of memory, floating address mask) : {}", sum_values_floating(&lines));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
mask = XXXXXXXXXXXXXXXXXXXXXXXXXXXXX1XXXX0X
mem[8] = 11
mem[7] = 101
mem[8] = 0
";

    #[test]
    fn part_a_example() {
        assert_eq!(sum_values(&parse(EXAMPLE)), 165);
    }

    #[test]
    fn part_b_example() {
        // Statement's part-two example program (address masking with floats).
        let program = "\
mask = 000000000000000000000000000000X1001X
mem[42] = 100
mask = 00000000000000000000000000000000X0XX
mem[26] = 1
";
        assert_eq!(sum_values_floating(&parse(program)), 208);
    }
}