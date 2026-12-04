//! Day 5: How About a Nice Game of Chess?
//!
//! Re-derived from the live statement (2026-12-04): "The eight-character
//! password for the door is generated one character at a time by finding
//! the MD5 hash of some Door ID (your puzzle input) and an increasing
//! integer index (starting with 0). A hash indicates the next character in
//! the password if its hexadecimal representation starts with five zeroes.
//! If it does, the sixth character in the hash is the next character of the
//! password."
//!
//! Statement's worked examples for door ID `abc`, each independently
//! re-checked against `md5sum`:
//!   - index 3231929 first produces a five-zero prefix; the hash is
//!     00000155f8105dff7f56ee10fa9b9abd, so the first character is `1`.
//!   - 5017308 produces the next interesting hash, "000008f82...", so the
//!     second character is `8`.
//!   - 5278568 discovers the third character `f`
//!     (hash 00000f9a2c309875e05c5a5d09f1b8c4).
//!   - "after continuing this search a total of eight times, the password
//!     is 18f47a30".
//!
//! Part One question: "Given the actual Door ID, what is the password?" —
//! the puzzle input is on its own line in `input.txt`.
//!
//! Part Two (revealed after Part One; live statement): "Instead of simply
//! filling in the password from left to right, the hash now also indicates
//! the position within the password to fill ... the sixth character
//! represents the position (0 - 7), and the seventh character is the
//! character to put in that position. A hash result of 000001f means that
//! f is the second character in the password. Use only the first result
//! for each position, and ignore invalid positions." Worked examples for
//! door ID `abc`, each re-checked against `md5sum`:
//!   - 3231929 produces 0000015... ; so 5 goes in position 1: `_5______`.
//!   - 5017308 (the Part One hit "000008f82...") specifies invalid
//!     position 8 and is ignored.
//!   - 5357525 produces 000004e... (hash 000004e597bd77c5cd2133e9d885fe7e);
//!     e goes in position 4: `_5__e___`.
//!   - "producing the password 05ace8e3".
//! Question: "Given the actual Door ID and this new method, what is the
//! password?" — "Your puzzle input is still" the same door ID.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Hex-encoded MD5 digest of `data`.
fn md5_hex(data: &[u8]) -> String {
    use md5::digest::Digest;
    let mut hasher = md5::Md5::new();
    hasher.update(data);
    let out = hasher.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// Part One: the eight-character password. Scan consecutive indices from 0,
/// taking hex[5] as the next character whenever the digest begins with five
/// zero nibbles.
fn part_a_password(door_id: &str) -> String {
    let seed = door_id.as_bytes();
    let mut buf = Vec::with_capacity(seed.len() + 20);
    let mut pwd = String::with_capacity(8);
    let mut idx: u64 = 0;
    while pwd.len() < 8 {
        buf.clear();
        buf.extend_from_slice(seed);
        buf.extend_from_slice(idx.to_string().as_bytes());
        let h = md5_hex(&buf);
        if h.starts_with("00000") {
            pwd.push(h.as_bytes()[5] as char);
        }
        idx += 1;
    }
    pwd
}

/// Part Two: the scattered password. Same five-zero rule, but the sixth
/// hex digit names a position 0-7 (higher digits are invalid) and the
/// seventh digit is the character placed there; only the first result for
/// each position counts.
fn part_b_password(door_id: &str) -> String {
    let seed = door_id.as_bytes();
    let mut buf = Vec::with_capacity(seed.len() + 20);
    let mut cells = [None; 8];
    let mut filled = 0;
    let mut idx: u64 = 0;
    while filled < 8 {
        buf.clear();
        buf.extend_from_slice(seed);
        buf.extend_from_slice(idx.to_string().as_bytes());
        let h = md5_hex(&buf);
        if h.starts_with("00000") {
            let pos = h.as_bytes()[5] - b'0';
            if pos < 8 && cells[pos as usize].is_none() {
                cells[pos as usize] = Some(h.as_bytes()[6] as char);
                filled += 1;
            }
        }
        idx += 1;
    }
    cells.iter().map(|c| c.expect("position filled before we stop")).collect()
}

fn load_input() -> String {
    let candidates = [
        PathBuf::from("input.txt"),
        env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .map(|dir| dir.join("input.txt"))
            .unwrap_or_default(),
    ];
    for path in &candidates {
        if let Ok(text) = fs::read_to_string(path) {
            return text.trim_end().to_string();
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    println!("Part A (five-zero MD5 password) : {}", part_a_password(&input));
    println!("Part B (position-scattered password) : {}", part_b_password(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement example, verified via `md5sum abc3231929`:
    /// "The first index which produces a hash that starts with five zeroes
    /// is 3231929" ... "the sixth character of the hash, and thus the first
    /// character of the password, is 1."
    #[test]
    fn first_interesting_index_for_abc_is_3231929_giving_1() {
        assert_eq!(md5_hex(b"abc3231929"), "00000155f8105dff7f56ee10fa9b9abd");
        let mut seen: Vec<char> = Vec::new();
        for i in 0..3231930_u64 {
            let h = md5_hex(format!("abc{i}").as_bytes());
            if h.starts_with("00000") {
                seen.push(h.as_bytes()[5] as char);
            }
        }
        assert_eq!(seen, vec!['1']);
    }

    /// Statement: "5017308 produces the next interesting hash, which starts
    /// with 000008f82..., so the second character of the password is 8."
    #[test]
    fn second_interesting_hash_starts_000008f82() {
        let h = md5_hex(b"abc5017308");
        assert_eq!(&h[0..10], "000008f82c");
        // Third hit overall: '1' then '8'.
        let mut seen = Vec::new();
        for i in 0..5017309_u64 {
            let h = md5_hex(format!("abc{i}").as_bytes());
            if h.starts_with("00000") {
                seen.push(h.as_bytes()[5] as char);
            }
        }
        assert_eq!(seen, vec!['1', '8']);
    }

    /// Statement: "The third time a hash starts with five zeroes is for
    /// abc5278568, discovering the character f."
    #[test]
    fn third_interesting_index_for_abc_is_5278568_giving_f() {
        let h = md5_hex(b"abc5278568");
        assert!(h.starts_with("00000f"));
        let mut seen = Vec::new();
        for i in 0..5278569_u64 {
            let h = md5_hex(format!("abc{i}").as_bytes());
            if h.starts_with("00000") {
                seen.push(h.as_bytes()[5] as char);
            }
        }
        assert_eq!(seen, vec!['1', '8', 'f']);
    }

    /// Statement: "In this example, after continuing this search a total of
    /// eight times, the password is 18f47a30."
    #[test]
    fn full_password_for_abc_is_18f47a30() {
        assert_eq!(part_a_password("abc"), "18f47a30");
    }

    /// Independently re-checked with a second MD5 implementation: the exact
    /// qualifying indices under "abc" before the password completes are
    /// [3231929, 5017308, 5278568, 5357525, 5708769, 6082117, 8036669,
    /// 8605828], whose sixth characters spell 18f47a30 — matching the
    /// statement's worked examples plus the finished password.
    #[test]
    fn only_eight_characters_are_taken() {
        let mut hits = Vec::new();
        for i in 0..8605829_u64 {
            let h = md5_hex(format!("abc{i}").as_bytes());
            if h.starts_with("00000") {
                hits.push((i, h.as_bytes()[5] as char));
            }
        }
        assert_eq!(
            hits.iter().map(|&(i, _)| i).collect::<Vec<_>>(),
            vec![3231929, 5017308, 5278568, 5357525, 5708769, 6082117, 8036669, 8605828]
        );
        assert_eq!(hits.len(), 8);
        assert_eq!(hits.iter().map(|&(_, c)| c).collect::<String>(), "18f47a30");
    }

    /// Part Two statement: "The first interesting hash is from abc3231929,
    /// which produces 0000015...; so, 5 goes in position 1."
    #[test]
    fn part_two_first_hit_puts_5_in_position_1() {
        let h = md5_hex(b"abc3231929");
        assert_eq!(&h[0..7], "0000015");
        // No earlier index fills any position.
        for i in 0..3231929_u64 {
            let h = md5_hex(format!("abc{i}").as_bytes());
            if h.starts_with("00000") {
                panic!("unexpected hit at {i}: {h}");
            }
        }
    }

    /// Part Two statement: 5017308 "produced an interesting hash; however,
    /// it is ignored, because it specifies an invalid position (8)".
    #[test]
    fn part_two_invalid_position_8_is_ignored() {
        let h = md5_hex(b"abc5017308");
        assert!(h.starts_with("000008"));
        assert!(h.as_bytes()[5] - b'0' >= 8);
    }

    /// Part Two statement: "The second interesting hash is at index
    /// 5357525, which produces 000004e...; so, e goes in position 4." —
    /// and no qualifying hit with a VALID position occurs between
    /// 3231929 and 5357525 (5017308 is the only hit, position 8).
    #[test]
    fn part_two_second_valid_hit_at_5357525_gives_e_at_position_4() {
        let h = md5_hex(b"abc5357525");
        assert_eq!(&h[0..8], "000004e5");
        let mut valid_hits = 0;
        for i in 3231930..=5357525_u64 {
            let h = md5_hex(format!("abc{i}").as_bytes());
            if h.starts_with("00000") && h.as_bytes()[5] - b'0' < 8 {
                valid_hits += 1;
            }
        }
        assert_eq!(valid_hits, 1); // only 5357525 itself
    }

    /// Part Two statement: "the final character falls into place, producing
    /// the password 05ace8e3".
    #[test]
    fn part_two_password_for_abc_is_05ace8e3() {
        assert_eq!(part_b_password("abc"), "05ace8e3");
    }

    /// Only the FIRST result for each position counts. Independently
    /// re-checked against a second MD5 implementation: under "abc", the
    /// valid-position hits before completion are exactly
    /// [3231929->pos1:'5', 5357525->pos4:'e', 5708769->pos7:'3',
    /// 8036669->pos3:'c', 8605828->pos0:'0', 8609554->pos6:'e',
    /// 8760605->pos7:'b'(DUP), 12763908->pos6:'6'(DUP),
    /// 13666005->pos5:'8', 13753421->pos2:'a'], completing at index
    /// 13753421 with password 05ace8e3.
    #[test]
    fn part_two_keeps_only_first_result_per_position() {
        // Re-scan from scratch, tracking every valid-position hit, and
        // verify the winner rule reproduces the statement's password while
        // the two duplicate-position hits (8760605, 12763908) are ignored.
        let mut first: [Option<(u64, char)>; 8] = [None; 8];
        let mut events: Vec<(u64, u8, char)> = Vec::new();
        for i in 0..13753422_u64 {
            let h = md5_hex(format!("abc{i}").as_bytes());
            if h.starts_with("00000") {
                let pos = h.as_bytes()[5] - b'0';
                let ch = h.as_bytes()[6] as char;
                if pos < 8 {
                    events.push((i, pos, ch));
                    if first[pos as usize].is_none() {
                        first[pos as usize] = Some((i, ch));
                    }
                }
            }
        }
        assert_eq!(
            events.iter().map(|&(i, pos, _)| (i, pos)).collect::<Vec<_>>(),
            vec![
                (3231929_u64, 1_u8),
                (5357525, 4),
                (5708769, 7),
                (8036669, 3),
                (8605828, 0),
                (8609554, 6),
                (8760605, 7),
                (12763908, 6),
                (13666005, 5),
                (13753421, 2)
            ]
        );
        assert!(first.iter().all(Option::is_some));
        // The duplicates must not appear among the per-position winners.
        for p in 0..8 {
            let (idx, _) = first[p].unwrap();
            assert_ne!(idx, 8760605, "pos {p} stolen by later hit");
            assert_ne!(idx, 12763908, "pos {p} stolen by later hit");
        }
        let pwd: String = first.iter().map(|o| o.unwrap().1).collect();
        assert_eq!(pwd, "05ace8e3");
    }
}