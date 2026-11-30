//! AoC 2015 Day 4 — "The Ideal Stocking Stuffer"
//!
//! Part A: smallest non-negative integer appended to the input whose MD5 begins
//! with five zero hex digits ("00000").
//! Part B: same, but the MD5 must begin with six zero hex digits ("000000").
//! Brute force over consecutive integers starting at 0.

use md5::Md5;
use md5::digest::Digest;

/// Hex-encoded MD5 of `data`.
pub fn md5_hex(data: &[u8]) -> String {
    let mut hasher = Md5::new();
    hasher.update(data);
    let out = hasher.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// True if the MD5 hex digest of `data` starts with `zero_digits` '0' characters.
/// Works on raw digest bytes to avoid allocating a hex string per candidate.
fn has_zero_prefix(data: &[u8], zero_digits: usize) -> bool {
    let mut hasher = Md5::new();
    hasher.update(data);
    let out = hasher.finalize();
    for i in 0..zero_digits {
        let byte_idx = i / 2;
        let nibble = if i % 2 == 0 {
            out[byte_idx] >> 4
        } else {
            out[byte_idx] & 0x0f
        };
        if nibble != 0 {
            return false;
        }
    }
    true
}

/// Smallest x >= 0 such that MD5(seed + x) begins with `zero_digits` zeros.
pub fn find_key(seed: &str, zero_digits: usize) -> u64 {
    let seed = seed.as_bytes();
    let mut buf = Vec::with_capacity(seed.len() + 20);
    let mut x: u64 = 0;
    loop {
        buf.clear();
        buf.extend_from_slice(seed);
        buf.extend_from_slice(x.to_string().as_bytes());
        if has_zero_prefix(&buf, zero_digits) {
            return x;
        }
        x += 1;
    }
}

/// Key for five leading zeros.
pub fn part_a(seed: &str) -> u64 {
    find_key(seed, 5)
}

/// Key for six leading zeros.
pub fn part_b(seed: &str) -> u64 {
    find_key(seed, 6)
}

fn read_input() -> String {
    let raw = std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir");
    raw.trim_end().to_string()
}

fn main() {
    let seed = read_input();
    println!("seed: {seed}");
    let a = part_a(&seed);
    let b = part_b(&seed);
    println!("Part A (5 zeros): {a}  md5={}", md5_hex(format!("{seed}{a}").as_bytes()));
    println!("Part B (6 zeros): {b}  md5={}", md5_hex(format!("{seed}{b}").as_bytes()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_known_vectors() {
        assert_eq!(md5_hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5_hex(b"a"), "0cc175b9c0f1b6a831c399e269772661");
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(
            md5_hex(b"message digest"),
            "f96b697d7cb7938d525a2f31aaf161d0"
        );
        assert_eq!(
            md5_hex(b"abcdefghijklmnopqrstuvwxyz"),
            "c3fcd3d76192e4007dfb496cca67e13b"
        );
    }

    #[test]
    fn statement_examples_abcdef() {
        // Verified independently with node crypto and coreutils md5sum:
        //   md5("abcdef609043")  = 000001dbbfa3a5c83a2d506429c7b00e
        //   md5("abcdef6742839") = 000000072a1e4320d13deee9d934ae29
        assert_eq!(part_a("abcdef"), 609043);
        assert_eq!(part_b("abcdef"), 6742839);
    }
}