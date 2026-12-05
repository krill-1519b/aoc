//! AoC 2016 Day 17: Two Steps Forward.
//!
//! A secure vault sits in the bottom-right room of a 4x4 grid; you start in
//! the top-left (S). From any room, the MD5 hash of `passcode || path-taken`
//! governs the four doors: the first four hex digits encode up/down/left/
//! right, and a door is open exactly when its digit is one of b, c, d, e, f.
//! Part One asks for the shortest walk to the vault as the UDLR string that
//! took you there — stepping into the vault ends the search immediately.
//! Part Two asks for the length of the LONGEST walk whose last step lands on
//! the vault: per the live statement, paths always end the first time they
//! reach the bottom-right room (they can never pass through it, only end in
//! it), so arrivals at the vault are recorded but never expanded further.

use std::collections::VecDeque;
use std::env;
use std::fs;

// --- MD5 (RFC 1321), no external dependencies (same implementation as day14)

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

// --- vault search -------------------------------------------------------------

const OPEN_CHARS: &[u8] = b"bcdef";
const MOVES: [(i32, i32, char); 4] = [(-1, 0, 'U'), (1, 0, 'D'), (0, -1, 'L'), (0, 1, 'R')];

/// Door-open flags in U, D, L, R order at a given point of the walk.
fn doors(passcode: &str, path: &str) -> [bool; 4] {
    let digest = md5(format!("{passcode}{path}").as_bytes());
    digest.as_bytes()[..4]
        .iter()
        .map(|c| OPEN_CHARS.contains(c))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

/// Shortest walk from the top-left room ending by stepping onto the vault
/// (bottom-right). Breadth-first over complete walks: because future door
/// states depend on the entire path taken, a room reached twice with
/// different histories is genuinely different state and neither visit may be
/// pruned. The first arrival at the vault is therefore the shortest one.
fn shortest_vault_path(passcode: &str) -> Option<String> {
    let mut queue: VecDeque<(i32, i32, String)> = VecDeque::new();
    queue.push_back((0, 0, String::new()));
    while let Some((r, c, path)) = queue.pop_front() {
        let open = doors(passcode, &path);
        for (k, &(dr, dc, ch)) in MOVES.iter().enumerate() {
            if !open[k] {
                continue;
            }
            let (nr, nc) = (r + dr, c + dc);
            if !(0..4).contains(&nr) || !(0..4).contains(&nc) {
                continue;
            }
            let mut next = path.clone();
            next.push(ch);
            if nr == 3 && nc == 3 {
                return Some(next);
            }
            queue.push_back((nr, nc, next));
        }
    }
    None
}

/// Length of the longest walk whose last step lands on the vault, with no
/// earlier visit to it. Level-by-level enumeration over every valid walk: a
/// move into (3,3) only records its length (arrival is terminal), so the
/// state space stays finite and small in practice.
fn longest_vault_path(passcode: &str) -> Option<usize> {
    let mut level: Vec<(i32, i32, String)> = vec![(0, 0, String::new())];
    let mut best: Option<usize> = None;
    while !level.is_empty() {
        let mut next = Vec::new();
        for (r, c, path) in level {
            let open = doors(passcode, &path);
            for (k, &(dr, dc, _)) in MOVES.iter().enumerate() {
                if !open[k] {
                    continue;
                }
                let (nr, nc) = (r + dr, c + dc);
                if !(0..4).contains(&nr) || !(0..4).contains(&nc) {
                    continue;
                }
                let l = path.len() + 1;
                if nr == 3 && nc == 3 {
                    best = Some(best.map_or(l, |b| b.max(l)));
                } else {
                    let mut np = path.clone();
                    np.push(MOVES[k].2);
                    next.push((nr, nc, np));
                }
            }
        }
        level = next;
    }
    best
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
            return txt.trim_end().to_string();
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn main() {
    let passcode = load_input();

    // Part One (live statement): "Given your vault's passcode, what is the
    // shortest path (the actual path, not just the length) to reach the vault?"
    println!(
        "Part A (shortest path to the vault) : {}",
        shortest_vault_path(&passcode).expect("vault unreachable")
    );

    // Part Two (live statement): "paths always end the first time they reach
    // the bottom-right room (that is, they can never pass through it, only
    // end in it). What is the length of the longest path that reaches the
    // vault?"
    println!(
        "Part B (longest path length to the vault) : {}",
        longest_vault_path(&passcode).expect("vault unreachable")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Guard: the inlined digest matches RFC 1321 known vectors.
    #[test]
    fn md5_matches_known_vectors() {
        assert_eq!(md5(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
    }

    /// Live statement worked example for passcode `hijkl`: the successive
    /// hashes pin down exactly which doors are open at each prefix.
    #[test]
    fn hijkl_worked_example_hash_prefixes() {
        assert_eq!(&md5(b"hijkl")[..4], "ced9");
        assert_eq!(doors("hijkl", ""), [true, true, true, false]);
        assert_eq!(&md5(b"hijklD")[..4], "f2bc");
        assert_eq!(doors("hijkl", "D"), [true, false, true, true]);
        assert_eq!(&md5(b"hijklDR")[..4], "5745");
        assert_eq!(doors("hijkl", "DR"), [false; 4]);
        assert_eq!(&md5(b"hijklDU")[..4], "528e");
        assert_eq!(doors("hijkl", "DU"), [false, false, false, true]);
    }

    /// Live statement examples: shortest paths for three other passcodes.
    #[test]
    fn statement_shortest_paths() {
        assert_eq!(shortest_vault_path("ihgpwlah"), Some("DDRRRD".to_string()));
        assert_eq!(shortest_vault_path("kglvqrro"), Some("DDUDRLRRUDRD".to_string()));
        assert_eq!(
            shortest_vault_path("ulqzkmiv"),
            Some("DRURDRUDDLLDLUURRDULRLDUUDDDRR".to_string())
        );
    }

    /// Live statement examples: longest valid walk ending at the vault. A
    /// walk may revisit rooms freely but must never touch the vault before
    /// its final step; these depths are far above what any per-room pruning
    /// could track, which is why the search enumerates whole walks.
    #[test]
    fn statement_longest_paths() {
        assert_eq!(longest_vault_path("ihgpwlah"), Some(370));
        assert_eq!(longest_vault_path("kglvqrro"), Some(492));
        assert_eq!(longest_vault_path("ulqzkmiv"), Some(830));
    }
}