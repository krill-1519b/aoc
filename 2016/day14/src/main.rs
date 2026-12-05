//! AoC 2016 Day 14: One-Time Pad.
//!
//! The key stream is built by hashing `salt || decimal index` for indexes
//! starting at 0, the digest written as lowercase hex. A hash at index `i`
//! is a one-time pad key only if it contains three of the same character in a
//! row (only the first such triplet in the hash counts) AND one of the next
//! 1000 hashes (`i+1 ..= i+1000`) contains that character five times in a
//! row. Part Two stretches each candidate by applying 2016 further MD5
//! digests to it before the same test.

use std::collections::VecDeque;
use std::env;
use std::fs;

// --- MD5 (RFC 1321), no external dependencies -------------------------------

const S: [u32; 64] = [
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9,
    14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15,
    21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
];

const K: [u32; 64] = [
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
];

/// Lowercase-hex MD5 digest of `data`.
fn md5(data: &[u8]) -> String {
    let len_bits = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&len_bits.to_le_bytes());

    let (mut a0, mut b0, mut c0, mut d0) = (0x6745_2301u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476);
    for chunk in msg.chunks_exact(64) {
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g): (u32, usize) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let old_d = d;
            d = c;
            c = b;
            let rotated = (a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g])).rotate_left(S[i]);
            b = b.wrapping_add(rotated);
            a = old_d;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }

    let mut out = Vec::with_capacity(16);
    for v in [a0, b0, c0, d0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.iter().map(|b| format!("{:02x}", b)).collect()
}

// --- key search ---------------------------------------------------------------

/// The character of the first (leftmost) triple of identical consecutive
/// characters in `hash`, if any.
fn first_triplet(hash: &str) -> Option<char> {
    let b = hash.as_bytes();
    (0..b.len().saturating_sub(2))
        .find(|&i| b[i] == b[i + 1] && b[i] == b[i + 2])
        .map(|i| b[i] as char)
}

/// Numeric value of a lowercase hex digit.
fn hex_digit(c: u8) -> u32 {
    if c <= b'9' {
        (c - b'0') as u32
    } else {
        (c - b'a' + 10) as u32
    }
}

/// Bitmask over hex digits: bit d set when digit d occurs five times in a row
/// in `hash`.
fn quint_mask(hash: &str) -> u16 {
    let mut mask: u16 = 0;
    let b = hash.as_bytes();
    for i in 0..b.len().saturating_sub(4) {
        if b[i] == b[i + 1] && b[i + 1] == b[i + 2] && b[i + 2] == b[i + 3] && b[i + 3] == b[i + 4]
        {
            mask |= 1 << hex_digit(b[i]);
        }
    }
    mask
}

/// Index producing the `nth` (1-based) one-time pad key. `rounds` is how many
/// MD5 digests are applied to `salt || index`: 1 for Part One, 2017 for Part
/// Two.
///
/// Keys are numbered by their triplet index: candidate `t` is a key iff some
/// digest `t+1..=t+1000` quints its character. Since deadlines `t+1000` rise
/// strictly with `t`, confirming each candidate exactly when its own window
/// closes counts keys in triplet-index order.
fn key_index(salt: &str, nth: usize, rounds: u32) -> usize {
    // masks keeps every digest's quint bitmask; win_count[d] is how many of
    // the digests in the current window (indices `i-999..=i`) quint digit d.
    let mut masks: Vec<u16> = Vec::new();
    let mut win_count = [0u32; 16];
    let mut pending: VecDeque<(usize, u32)> = VecDeque::new(); // (triplet index, digit)
    let mut found = 0usize;
    let mut index = 0usize;
    loop {
        let mut digest = md5(format!("{salt}{index}").as_bytes());
        for _ in 1..rounds {
            digest = md5(digest.as_bytes());
        }
        let m = quint_mask(&digest) as u32;
        if index >= 1000 {
            let old = masks[index - 1000] as u32;
            for d in 0..16u32 {
                win_count[d as usize] -= (old >> d) & 1;
            }
        }
        for d in 0..16u32 {
            win_count[d as usize] += (m >> d) & 1;
        }
        masks.push(m as u16);
        // Confirm candidates whose window just closed, in creation (= index)
        // order. At step t+1000 the window holds exactly indices t+1..=t+1000.
        while let Some(&(t, d)) = pending.front() {
            if t + 1000 != index {
                break;
            }
            pending.pop_front();
            if win_count[d as usize] > 0 {
                found += 1;
                if found == nth {
                    return t;
                }
            }
        }
        if let Some(ch) = first_triplet(&digest) {
            pending.push_back((index, hex_digit(ch as u8)));
        }
        index += 1;
    }
}

fn load_input() -> String {
    let candidates = [
        env::current_dir().ok(),
        option_env!("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from),
    ]
    .into_iter()
    .flatten();
    for base in candidates {
        let path = base.join("input.txt");
        if let Ok(txt) = fs::read_to_string(&path) {
            return txt;
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn main() {
    let raw = load_input();
    let salt = raw.trim();

    // Part One (live statement): "what index produces your 64th one-time pad
    // key?" — plain MD5 per index.
    println!(
        "Part A (index of the 64th key, plain MD5) : {}",
        key_index(salt, 64, 1)
    );

    // Part Two (statement appears after Part One is submitted): each candidate
    // hash is stretched through 2016 extra MD5 passes before being tested.
    println!(
        "Part B (index of the 64th key, 2016 extra MD5 passes) : {}",
        key_index(salt, 64, 2017)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Known-answer vectors that pin the MD5 implementation itself.
    #[test]
    fn md5_matches_known_vectors() {
        assert_eq!(md5(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        // Statement quotes the abc18 digest fragment "...cc38887a5...".
        assert!(md5(b"abc18").contains("cc38887a5"));
    }

    /// Live statement: with salt `abc`, the first index whose hash holds a
    /// triple is 18, and that triple is `888`.
    #[test]
    fn abc_first_triple_is_at_18_for_eight() {
        assert_eq!(first_triplet(&md5(b"abc18")), Some('8'));
        for i in 0..18 {
            assert_eq!(first_triplet(&md5(format!("abc{i}").as_bytes())), None, "index {i}");
        }
    }

    /// Live statement: no index 19..1018 completes the `8` triple from 18,
    /// which is what makes 18 not a key.
    #[test]
    fn abc_no_eight_quint_up_to_1018() {
        for i in 19..=1018 {
            assert_eq!(quint_mask(&md5(format!("abc{i}").as_bytes())) & 0x0100, 0, "index {i} holds 88888");
        }
    }

    /// Live statement: index 39 (`eee`) is the first key — completed by the
    /// `eeeee` at index 816 — and 92 (`999`) is the second, completed by the
    /// `99999` at index 200.
    #[test]
    fn abc_keys_match_statement_indexes() {
        assert!(md5(b"abc816").contains("eeeee"));
        assert!(md5(b"abc200").contains("99999"));
        assert_eq!(key_index("abc", 1, 1), 39);
        assert_eq!(key_index("abc", 2, 1), 92);
    }

    /// Live statement: with salt `abc` the 64th key sits at index 22728.
    #[test]
    fn abc_64th_key_is_at_22728() {
        assert_eq!(key_index("abc", 64, 1), 22728);
    }
}