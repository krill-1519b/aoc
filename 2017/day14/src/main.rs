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

/// Length-sequence suffix appended to every row hash
/// ("add the following lengths to the end of the sequence:
/// 17, 31, 73, 47, 23" — the same Full Knot Hash machinery as before).
const MAGIC: &[u32] = &[17, 31, 73, 47, 23];
/// "Run a total of 64 rounds".
const ROUNDS: usize = 64;
/// The grid is 128 rows of 128 bits each, one Full Knot Hash per row.
const ROWS: usize = 128;
const COLS: usize = 128;

/// One pass over whatever list it is given, carrying position/skip state
/// between passes so multi-round hashing stays cumulative. Mirrors the
/// Day 10 implementation exactly.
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
            let a = (pos + k) % n;
            let b = (pos + len - 1 - k) % n;
            list.swap(a, b);
        }
        pos = (pos + len + skip) % n;
        skip += 1;
    }
    Some((pos, skip))
}

/// Dense hash: fold each sixteen-value block with XOR, print two lowercase
/// hex digits per byte. Input must be 16 blocks long.
pub fn dense_hash(sparse: &[u32]) -> Option<String> {
    if sparse.len() != 256 || sparse.len() % 16 != 0 {
        return None;
    }
    Some(
        sparse
            .chunks_exact(16)
            .map(|block| block.iter().fold(0u32, |acc, &v| acc ^ v))
            .map(|v| format!("{:02x}", v))
            .collect(),
    )
}

/// Full Knot Hash of an ASCII key (empty allowed: its length sequence is
/// just the magic suffix): code points plus the magic lengths, run
/// cumulatively across all 64 rounds.
pub fn full_knot_hash(key: &str) -> Option<String> {
    if !key.chars().all(|c| c.is_ascii()) {
        return None;
    }
    let mut lens: Vec<u32> = key.bytes().map(|b| b as u32).collect();
    lens.extend_from_slice(MAGIC);
    let mut list: Vec<u32> = (0..256).collect();
    let (mut pos, mut skip) = (0, 0);
    for _ in 0..ROUNDS {
        let carried = knot_round(&mut list, &lens, pos, skip)?;
        (pos, skip) = carried;
    }
    dense_hash(&list)
}

/// Expand a 32-digit hex string into 128 bits, high-bit first: each hex
/// digit becomes four binary values starting with its most significant
/// bit ("a0c2... -> 1010000011000010...").
pub fn hex_to_bits(hex: &str) -> Option<Vec<bool>> {
    if hex.len() != COLS / 4 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(
        hex.bytes()
            .flat_map(|b| {
                let nibble = match b {
                    b'0'..=b'9' => b - b'0',
                    b'a'..=b'f' => b - b'a' + 10,
                    _ => b - b'A' + 10,
                };
                (0..4).map(move |shift| ((nibble >> (3 - shift)) & 1) == 1)
            })
            .collect(),
    )
}

/// Key parser: framing whitespace is stripped; anything non-ASCII or
/// containing line breaks inside the key (or nothing at all) is rejected.
pub fn parse_key(input: &str) -> Option<String> {
    let key = input.trim();
    if key.is_empty()
        || !key.chars().all(|c| c.is_ascii() && !c.is_whitespace())
    {
        return None;
    }
    Some(key.to_owned())
}

/// Build the whole used/free grid: row r is the bit expansion of the Full
/// Knot Hash of `key-<r>`.
pub fn build_grid(key: &str) -> Option<Vec<Vec<bool>>> {
    let mut rows = Vec::new();
    for r in 0..ROWS {
        let h = full_knot_hash(&format!("{key}-{r}"))?;
        rows.push(hex_to_bits(&h)?);
    }
    Some(rows)
}

/// How many squares are used across the whole grid.
pub fn part_one(input: &str) -> Option<u64> {
    let key = parse_key(input)?;
    let grid = build_grid(&key)?;
    Some(
        grid.iter()
            .map(|row| row.iter().filter(|&&b| b).count())
            .sum::<usize>() as u64,
    )
}

/// Number of connected regions of used squares (4-neighbourhood: shared
/// edge, no diagonals), found by flood fill from every unseen used square.
pub fn part_two(input: &str) -> Option<u64> {
    let key = parse_key(input)?;
    let grid = build_grid(&key)?;
    let mut seen = vec![vec![false; COLS]; ROWS];
    let mut groups = 0u64;
    for r in 0..ROWS {
        for c in 0..COLS {
            if !grid[r][c] || seen[r][c] {
                continue;
            }
            groups += 1;
            // Iterative DFS; the stack holds (row, col) pairs flattened.
            let mut stack = vec![(r * COLS + c) as usize];
            seen[r][c] = true;
            while let Some(p) = stack.pop() {
                let (y, x) = (p / COLS, p % COLS);
                for (dy, dx) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let ny = y as i64 + dy;
                    let nx = x as i64 + dx;
                    if ny < 0 || ny >= ROWS as i64 || nx < 0 || nx >= COLS as i64 {
                        continue;
                    }
                    let (ny, nx) = (ny as usize, nx as usize);
                    if grid[ny][nx] && !seen[ny][nx] {
                        seen[ny][nx] = true;
                        stack.push(ny * COLS + nx);
                    }
                }
            }
        }
    }
    Some(groups)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement worked example for the hex-to-bits rule, verbatim:
    ///   0 becomes 0000, 1 becomes 0001, e becomes 1110, f becomes 1111,
    ///   and so on; a hash that begins with a0c2017… would begin with
    ///   10100000110000100000000101110000… in binary.
    #[test]
    fn statement_hex_bit_expansion() {
        let first4 = |d: char| -> String {
            let mut s = d.to_string();
            s.push_str(&"0".repeat(31));
            hex_to_bits(&s)
                .unwrap()[..4]
                .iter()
                .map(|&b| if b { '1' } else { '0' })
                .collect()
        };
        // Each bullet of the statement, in order.
        assert_eq!(first4('0'), "0000");
        assert_eq!(first4('1'), "0001");
        assert_eq!(first4('e'), "1110");
        assert_eq!(first4('f'), "1111");
        // And the chained prefix: a hash beginning a0c2… opens with
        // 1010000011000010… when read high-bit first.
        let s = format!("a0c2{}", "0".repeat(28));
        let bits: String = hex_to_bits(&s)
            .unwrap()[..16]
            .iter()
            .map(|&b| if b { '1' } else { '0' })
            .collect();
        assert_eq!(bits, "1010000011000010");
    }

    /// Every knot-hash value printed anywhere in AoC statements still
    /// holds with this copy of the machinery (guards against drift from
    /// the Day 10 implementation these constants were validated on).
    #[test]
    fn official_full_knot_hashes_reproduce() {
        for (input, want) in [
            ("", "a2582a3a0e66e6e86e3812dcb672a272"),
            ("AoC 2017", "33efeb34ea91902bb2f59c9920caa6cd"),
            ("1,2,3", "3efbe78a8d82f29979031a4aa0b16a9d"),
            ("1,2,4", "63960835bcdc130f0b66d7ff4f6a5a8e"),
        ] {
            assert_eq!(full_knot_hash(input), Some(want.to_owned()), "{input:?}");
        }
    }

    /// Statement walkthrough for key `flqrgnkx`, both pins verbatim from
    /// the live page. The 8x8 block was extracted programmatically from
    /// the saved page's `<code>` span (rows cleaned of the decorative
    /// arrows), never re-typed.
    const EX_BLOCK: [&str; 8] = [
        "##.#.#..",
        ".#.#.#.#",
        "....#.#.",
        "#.#.##.#",
        ".##.#...",
        "##..#..#",
        ".#...#..",
        "##.#.##.",
    ];

    #[test]
    fn statement_flqrgnkx_walkthrough() {
        let grid = build_grid("flqrgnkx").unwrap();
        for (r, expected) in EX_BLOCK.iter().enumerate() {
            let got: String = grid[r][..8]
                .iter()
                .map(|&b| if b { '#' } else { '.' })
                .collect();
            assert_eq!(&got, expected, "row {r}");
        }
        // "In this example, 8108 squares are used across the entire
        // 128x128 grid."
        assert_eq!(part_one("flqrgnkx"), Some(8108));
        // Part-two prose for the same key: "In total, in this example,
        // 1242 regions are present" (region adjacency excludes diagonals).
        assert_eq!(part_two("flqrgnkx"), Some(1242));
    }

    #[test]
    fn parser_and_width_rules() {
        for bad in ["", "   \t\n", "ab\ncd", "abc\u{e9}", "ab cd"] {
            assert_eq!(parse_key(bad), None, "should reject {bad:?}");
            assert_eq!(part_one(bad), None);
            assert_eq!(part_two(bad), None);
        }
        assert_eq!(parse_key("\nstpzcrnm \n"), Some("stpzcrnm".to_owned()));
        // Grid geometry invariants: 128 rows x 128 bits, always.
        let g = build_grid("stpzcrnm").unwrap();
        assert_eq!(g.len(), 128);
        assert!(g.iter().all(|r| r.len() == 128));
        assert_eq!(
            full_knot_hash("stpzcrnm-0"),
            Some("5df8d9352a0c753be0afcf1dc6a60ed2".to_owned())
        );
        // hex_to_bits width/format guards.
        assert_eq!(hex_to_bits("abc"), None);
        assert_eq!(hex_to_bits(&"0".repeat(31)), None);
        assert_eq!(hex_to_bits(&"g".repeat(32)), None);
        // a=1010, b=1011 read high-bit first.
        assert_eq!(
            hex_to_bits("abcdef0123456789fffffffffffffffe").unwrap()[..8],
            [true, false, true, false, true, false, true, true]
        );
    }

    /// Region counting on hand-built matrices: diagonal touches do NOT
    /// merge regions; holes make separate rings when only diagonally
    /// adjacent; the whole frame counts as one ring around its hole.
    #[test]
    fn region_connectivity_shapes() {
        let count = |m: &[[bool; 4]; 4]| -> Option<u64> {
            let mut seen = [[false; 4]; 4];
            let mut groups = 0u64;
            for r in 0..4 {
                for c in 0..4 {
                    if !m[r][c] || seen[r][c] {
                        continue;
                    }
                    groups += 1;
                    let mut stack = vec![(r, c)];
                    seen[r][c] = true;
                    while let Some((y, x)) = stack.pop() {
                        for (dy, dx) in [(1i64, 0), (-1, 0), (0, 1), (0, -1)] {
                            let ny = y as i64 + dy;
                            let nx = x as i64 + dx;
                            if (0..4).contains(&ny) && (0..4).contains(&nx) {
                                let (ny, nx) = (ny as usize, nx as usize);
                                if m[ny][nx] && !seen[ny][nx] {
                                    seen[ny][nx] = true;
                                    stack.push((ny, nx));
                                }
                            }
                        }
                    }
                }
            }
            Some(groups)
        };
        // Two diagonally touching squares share no edge: two regions.
        assert_eq!(
            count(&[
                [true, false, false, false],
                [false, true, false, false],
                [false, false, false, false],
                [false, false, false, false],
            ]),
            Some(2)
        );
        // The same four squares placed edge-to-edge in a single diagonal
        // staircase merge into one region step by step.
        assert_eq!(
            count(&[
                [true, false, false, false],
                [true, true, false, false],
                [false, true, true, false],
                [false, false, true, true],
            ]),
            Some(1)
        );
        // A border ring around one empty centre: one region, even though
        // the corners only touch edge-neighbours of their neighbours.
        assert_eq!(
            count(&[
                [true, true, true, true],
                [true, false, false, true],
                [true, false, false, true],
                [true, true, true, true],
            ]),
            Some(1)
        );
        // Same ring but the bottom-right corner removed: still one region.
        assert_eq!(
            count(&[
                [true, true, true, true],
                [true, false, false, true],
                [true, false, false, false],
                [true, true, false, false],
            ]),
            Some(1)
        );
        // Empty matrix has no regions at all.
        assert_eq!(count(&[[false; 4]; 4]), Some(0));
    }

    /// Real served input, pinned against the same bytes: 9 raw bytes
    /// "stpzcrnm\n"; first row hashes to a known value; answers
    /// cross-checked against an independent Node implementation over the
    /// same key (which reproduces the flqrgnkx example letter-for-letter,
    /// including its 8108-square total and the statement's 8x8 block).
    #[test]
    fn real_input_shape_and_answers() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 9);
        assert_eq!(txt, "stpzcrnm\n");
        assert_eq!(part_one(&txt), Some(8250));
        assert_eq!(part_two(&txt), Some(1113));
    }
}

fn main() {
    let input = load_input();
    match (part_one(&input), part_two(&input)) {
        (Some(a), Some(b)) => {
            println!("Part A (squares used across the 128x128 grid) : {}", a);
            println!(
                "Part B (regions of used squares, adjacency excluding diagonals) : {}",
                b
            );
        }
        _ => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}