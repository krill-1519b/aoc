use std::fs;
use std::path::Path;

const DIVISION: u64 = 20201227;
const SUBJECT: u64 = 7;

/// Transform the subject number: multiply by itself `loop_size` times, mod 20201227.
fn transform(subject: u64, loop_size: u64) -> u64 {
    let mut value = 1;
    for _ in 0..loop_size {
        value = value * subject % DIVISION;
    }
    value
}

/// Find the loop size that transforms SUBJECT into `public_key` (brute force).
fn loop_size(public_key: u64) -> u64 {
    let mut value = 1;
    let mut size = 0;
    while value != public_key {
        value = value * SUBJECT % DIVISION;
        size += 1;
    }
    size
}

/// Part A: the encryption key from the two public keys.
fn encryption_key(card_pub: u64, door_pub: u64) -> u64 {
    let card_loop = loop_size(card_pub);
    let door_loop = loop_size(door_pub);
    // Both orders must agree; compute via the card's loop over the door's key.
    let key = transform(door_pub, card_loop);
    assert_eq!(key, transform(card_pub, door_loop));
    key
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let mut keys: Vec<u64> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().parse().unwrap())
        .collect();
    keys.sort(); // card and door public keys, order irrelevant
    println!("Part A (encryption key) : {}", encryption_key(keys[0], keys[1]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_example() {
        // Statement: subject 7 with loop size 8 -> 5764801; loop size 11 -> 17807724.
        assert_eq!(transform(7, 8), 5764801);
        assert_eq!(transform(7, 11), 17807724);
    }

    #[test]
    fn part_a_example() {
        assert_eq!(encryption_key(5764801, 17807724), 14897079);
    }
}