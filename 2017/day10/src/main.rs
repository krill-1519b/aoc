use std::env;
use std::fs;
use std::path::PathBuf;

fn load_input() -> String {
    for base in [
        PathBuf::from("."),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    ] {
        let p = base.join("input.txt");
        if let Ok(s) = fs::read_to_string(&p) {
            return s;
        }
    }
    eprintln!("could not find input.txt");
    std::process::exit(1);
}

/// Length-sequence suffix appended for the full Knot Hash ("add the following
/// lengths to the end of the sequence: 17, 31, 73, 47, 23").
const MAGIC: &[u32] = &[17, 31, 73, 47, 23];
/// "Run a total of 64 rounds".
const ROUNDS: usize = 64;

/// Parse a comma-separated length sequence. Framing whitespace (spaces,
/// newlines, tabs) is stripped before splitting; empty tokens, non-digit
/// tokens, i32 overflow, and any length above 255 ("lengths larger than the
/// size of the list are invalid") yield None.
pub fn parse_lengths(input: &str) -> Option<Vec<u32>> {
    let compact: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for tok in compact.split(',') {
        if tok.is_empty() || !tok.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let v: u32 = tok.parse().ok()?;
        if v > 255 {
            return None;
        }
        out.push(v);
    }
    Some(out)
}

/// One pass of the knot over whatever list it is given, starting from
/// `start_pos`/`start_skip`. Each length must not exceed the list size.
/// Returns the position/skip to carry into the next round. Mutates the list.
fn knot_round(
    list: &mut [u32],
    lens: &[u32],
    start_pos: usize,
    start_skip: usize,
) -> Option<(usize, usize)> {
    let n = list.len();
    let mut pos = start_pos % n;
    let mut skip = start_skip;
    for &len in lens {
        let len = len as usize;
        if len > n {
            return None;
        }
        for k in 0..len / 2 {
            // Mirror pairs of the window pos..pos+len-1 around the circle.
            let a = (pos + k) % n;
            let b = (pos + len - 1 - k) % n;
            list.swap(a, b);
        }
        pos = (pos + len + skip) % n;
        skip += 1;
    }
    Some((pos, skip))
}

pub fn part_one(input: &str) -> Option<u64> {
    let lens = parse_lengths(input)?;
    let mut list: Vec<u32> = (0..256).collect();
    knot_round(&mut list, &lens, 0, 0)?;
    Some(list[0] as u64 * list[1] as u64)
}

/// Dense hash: each block of sixteen sparse values is XOR-folded, then printed
/// as two lowercase hex digits each (leading zero included).
pub fn dense_hash(sparse: &[u32]) -> String {
    sparse
        .chunks_exact(16)
        .map(|block| block.iter().fold(0u32, |acc, &v| acc ^ v))
        .map(|v| format!("{:02x}", v))
        .collect()
}

pub fn part_two(input: &str) -> Option<String> {
    let s = input.trim();
    if !s.chars().all(|c| c.is_ascii()) {
        return None;
    }
    let mut lens: Vec<u32> = s.bytes().map(|b| b as u32).collect();
    lens.extend_from_slice(MAGIC);
    let mut list: Vec<u32> = (0..256).collect();
    let (mut pos, mut skip) = (0, 0);
    for _ in 0..ROUNDS {
        let carried = knot_round(&mut list, &lens, pos, skip)?;
        (pos, skip) = carried;
    }
    Some(dense_hash(&list))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run the statement's small-list walkthrough one length at a time and
    /// pin the state (list + current position + skip size) after each step,
    /// verbatim from the live page:
    ///   begins        [0] 1 2 3 4
    ///   length 3      2 1 0 [3] 4   (skip grows to 1)
    ///   length 4      4 3 0 [1] 2   (wrap: move of 5 laps fully, skip to 2)
    ///   length 1      4 [3] 0 1 2   (single-element reversal no-op, skip to 3)
    ///   length 5      3 4 2 1 [0]   (reverses every element, skip to 4)
    #[test]
    fn statement_small_list_walkthrough() {
        let mut list = vec![0, 1, 2, 3, 4];
        let mut pos = 0;
        let mut skip = 0;
        let expected: [([u32; 5], usize, usize); 4] = [
            ([2, 1, 0, 3, 4], 3, 1),
            ([4, 3, 0, 1, 2], 3, 2),
            ([4, 3, 0, 1, 2], 1, 3),
            ([3, 4, 2, 1, 0], 4, 4),
        ];
        for (i, len) in [3, 4, 1, 5].into_iter().enumerate() {
            let (np, ns) = knot_round(&mut list, &[len], pos, skip).unwrap();
            (pos, skip) = (np, ns);
            assert_eq!(list.as_slice(), &expected[i].0, "list after length {}", len);
            assert_eq!((pos, skip), (expected[i].1, expected[i].2), "state after length {}", len);
        }
        // "The first two numbers in the list end up being 3 and 4 … multiply
        // them together to produce 12."
        assert_eq!(list[0] as u64 * list[1] as u64, 12);
    }

    /// Carry-over between rounds, pinned by the part-two example: the second
    /// round of that scenario starts with the previous round's current
    /// position (4) and skip size (4).
    #[test]
    fn position_and_skip_carry_between_rounds() {
        let mut list = vec![0u32, 1, 2, 3, 4];
        let (pos, skip) = knot_round(&mut list, &[3, 4, 1, 5], 0, 0).unwrap();
        assert_eq!((pos, skip), (4, 4));
        // Feeding those back in continues correctly: one more round with the
        // same lengths lands on a different, well-defined state rather than
        // restarting.
        let before = list.clone();
        let (_, skip2) = knot_round(&mut list, &[3, 4, 1, 5], pos, skip).unwrap();
        assert_eq!(skip2, 8);
        assert_ne!(list, before);
    }

    /// Full-Knot-Hash examples, verbatim from the live page:
    ///   The empty string becomes a2582a3a0e66e6e86e3812dcb672a272.
    ///   AoC 2017             becomes 33efeb34ea91902bb2f59c9920caa6cd.
    ///   1,2,3                becomes 3efbe78a8d82f29979031a4aa0b16a9d.
    ///   1,2,4                becomes 63960835bcdc130f0b66d7ff4f6a5a8e.
    #[test]
    fn statement_knot_hash_examples() {
        for (input, want) in [
            ("", "a2582a3a0e66e6e86e3812dcb672a272"),
            ("AoC 2017", "33efeb34ea91902bb2f59c9920caa6cd"),
            ("1,2,3", "3efbe78a8d82f29979031a4aa0b16a9d"),
            ("1,2,4", "63960835bcdc130f0b66d7ff4f6a5a8e"),
        ] {
            assert_eq!(part_two(input), Some(want.to_owned()));
        }
    }

    /// XOR worked example, verbatim: 65^27^9^1^4^3^40^50^91^7^6^0^2^5^68^22
    /// = 64 (= 0x40 as a dense byte). Built here as a real dense-hash block so
    /// the folding code itself is what gets exercised.
    #[test]
    fn xor_worked_example_first_block() {
        let mut sparse = vec![0u32; 256];
        sparse[..16].copy_from_slice(&[
            65, 27, 9, 1, 4, 3, 40, 50, 91, 7, 6, 0, 2, 5, 68, 22,
        ]);
        assert!(dense_hash(&sparse).starts_with("40"), "first dense byte");
    }

    /// Hex formatting rule, verbatim: "if your first three numbers are 64, 7,
    /// 255, they correspond to the hexadecimal numbers 40, 07, ff, and so the
    /// first six characters of the hash would be 4007ff" — plus always 32
    /// digits total.
    #[test]
    fn dense_hash_hex_formatting() {
        let mut sparse = vec![0u32; 256];
        sparse[16] = 7; // second block folds to 7 -> "07"
        sparse[32] = 255; // third block folds to 255 -> "ff"
        sparse[0] = 64; // first block folds to 64 -> "40"
        let h = dense_hash(&sparse);
        assert_eq!(h.len(), 32);
        assert!(h.starts_with("4007ff"), "got {h}");
        assert!(h.ends_with(&"00".repeat(13)));
    }

    #[test]
    fn parser_rejects_bad_inputs() {
        for bad in [
            "",
            "   \t\n",
            ",",           // empty token
            "1,,2",        // empty token
            "-1",          // sign
            "1,-2,3",      // sign
            "abc",         // non-digits
            "1,a",         // non-digits
            "256",         // larger than the 256-element list: invalid
            "1,0,99999999999999999999999", // overflow
            "1;2",         // stray punctuation
        ] {
            assert_eq!(parse_lengths(bad), None, "should reject {bad:?}");
            assert_eq!(part_one(bad), None, "part_one should reject {bad:?}");
        }
        // Framing whitespace inside or around the sequence is fine.
        assert_eq!(
            parse_lengths("\n 1 , 2\t,\n3 "),
            Some(vec![1, 2, 3])
        );
        // Single zero-length does nothing; product stays 0*1.
        assert_eq!(part_one("0"), Some(0));
        assert_eq!(part_one("1"), Some(0));
        // 255 is legal (maximum valid length).
        assert_eq!(parse_lengths("255"), Some(vec![255]));
        // Non-ASCII cannot be hashed under ASCII codes.
        assert_eq!(part_two("1,2,\u{e9}"), None);
    }

    /// Real served input, pinned against the same bytes: 52 raw bytes with a
    /// single trailing newline; 16 lengths, min 0, max 255. Answers
    /// cross-checked against an independent Node implementation over the same
    /// bytes (which also reproduces all four official statement hashes).
    const REAL: &str = "88,88,211,106,141,1,78,254,2,111,77,255,90,0,54,205";

    #[test]
    fn real_input_shape_and_answers() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 52);
        assert_eq!(txt, format!("{REAL}\n"));
        let lens = parse_lengths(&txt).unwrap();
        assert_eq!(lens.len(), 16);
        assert_eq!(*lens.iter().max().unwrap(), 255);
        assert_eq!(*lens.iter().min().unwrap(), 0);
        assert_eq!(part_one(&txt), Some(11375));
        assert_eq!(
            part_two(&txt),
            Some("e0387e2ad112b7c2ef344e44885fe4d8".to_owned())
        );
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!(
                "Part A (product of the first two numbers in the 256-element list) : {}",
                a
            );
            println!(
                "Part B (Knot Hash of the input as an ASCII string) : {}",
                b
            );
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}