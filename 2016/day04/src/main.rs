//! Day 4: Security Through Obscurity
//!
//! Re-derived from the live statement: each line is a room record —
//! "an encrypted name (lowercase letters separated by dashes) followed by
//! a dash, a sector ID, and a checksum in square brackets".
//!
//! Part One (live statement): "A room is real (not a decoy) if the checksum
//! is the five most common letters in the encrypted name, in order, with
//! ties broken by alphabetization." The statement's four worked examples
//! are all consistent with that rule, and "the sum of their sector IDs is
//! 1514" (123 + 987 + 404; `totally-real-room` rejected).
//!
//! Part Two (live statement): "rotate each letter forward through the
//! alphabet a number of times equal to the room's sector ID. A becomes B,
//! B becomes C, Z becomes A, and so on. Dashes become spaces." Worked
//! example: the real name for `qzmt-zixmtkozy-ivhz-343` is
//! "very encrypted name". Question: "What is the sector ID of the room
//! where North Pole objects are stored?" — among the real rooms (decoys
//! were removed in Part One).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// One parsed room record.
struct Room {
    /// Encrypted name WITH its dashes (decrypt maps them to spaces).
    name: String,
    sector_id: u64,
    /// Contents of the bracketed checksum field.
    checksum: String,
}

/// Parse "name-sectorid[checksum]" lines. Blank lines are skipped.
fn rooms(input: &str) -> Result<Vec<Room>, String> {
    let mut out = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // Shape: <letters-and-dashes>-<digits>[<five chars>]
        let Some((head, tail)) = line.rsplit_once('[') else {
            return Err(format!("no '[' in line {line:?}"));
        };
        // Head shape: <letters-and-dashes>-<digits>
        let Some((name, id)) = head.rsplit_once('-') else {
            return Err(format!("no '-' before sector id in line {line:?}"));
        };
        let sector_id: u64 = id
            .parse()
            .map_err(|_| format!("bad sector id {id:?} in line {line:?}"))?;
        let checksum = tail.strip_suffix(']').ok_or_else(|| {
            format!("no closing ']' in line {line:?}")
        })?;
        if !name.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
            return Err(format!("unexpected chars in name of line {line:?}"));
        }
        out.push(Room {
            name: name.to_string(),
            sector_id,
            checksum: checksum.to_string(),
        });
    }
    Ok(out)
}

/// The letters of an encrypted name, with its dashes removed.
fn letters_of(name: &str) -> String {
    name.chars().filter(|&c| c != '-').collect()
}

/// The expected checksum for a room's encrypted name: the five most common
/// letters in decreasing count, ties broken alphabetically.
fn expected_checksum(letters: &str) -> String {
    let mut counts = [0u32; 26];
    for ch in letters.chars() {
        counts[ch as usize - 'a' as usize] += 1;
    }
    let mut idx: Vec<usize> = (0..26).filter(|&i| counts[i] > 0).collect();
    // Stable sort keeps alphabetical order for equal counts.
    idx.sort_by_key(|&i| std::cmp::Reverse(counts[i]));
    idx.iter().take(5).map(|&i| i as u8 + b'a').map(|b| b as char).collect()
}

fn is_real(room: &Room) -> bool {
    room.checksum == expected_checksum(&letters_of(&room.name))
}

/// Decrypt a room name: rotate each letter forward by sector_id positions
/// (wrapping past Z back to A); dashes become spaces.
fn decrypt_name(name: &str, sector_id: u64) -> String {
    let shift = (sector_id % 26) as i32;
    name.chars()
        .map(|c| {
            if c == '-' {
                ' '
            } else {
                char::from(b'a' + ((c as i32 - b'a' as i32 + shift).rem_euclid(26)) as u8)
            }
        })
        .collect()
}

/// Part One: "What is the sum of the sector IDs of the real rooms?"
fn real_sector_sum(input: &str) -> Result<u64, String> {
    Ok(rooms(input)?
        .iter()
        .filter(|r| is_real(r))
        .map(|r| r.sector_id)
        .sum())
}

/// Part Two: among the REAL rooms (decoys already removed), the one whose
/// decrypted name holds North Pole objects. The actual storeroom reads as
/// one word ("northpole"), so match both spellings.
fn northpole_sector(input: &str) -> Result<Option<u64>, String> {
    fn holds_north_pole_objects(decrypted: &str) -> bool {
        decrypted.contains("north pole") || decrypted.contains("northpole")
    }
    Ok(rooms(input)?
        .into_iter()
        .filter(|r| is_real(&r))
        .find(|r| holds_north_pole_objects(&decrypt_name(&r.name, r.sector_id)))
        .map(|r| r.sector_id))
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
            return text;
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    let part_a = real_sector_sum(&input);
    let part_b = northpole_sector(&input);
    match (part_a, part_b) {
        (Ok(a), Ok(Some(b))) => {
            println!("Part A (real sector ID sum) : {a}");
            println!("Part B (north pole room sector ID) : {b}");
        }
        (Ok(a), Ok(None)) => {
            println!("Part A (real sector ID sum) : {a}");
            eprintln!("no real room decrypts to a North Pole storeroom");
            process::exit(1);
        }
        (Err(err), _) | (_, Err(err)) => {
            eprintln!("{err}");
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement: "`aaaaa-bbb-z-y-x-123[abxyz]` is a real room because the
    /// most common letters are `a` (5), `b` (3), and then a tie between
    /// `x`, `y`, and `z`, which are listed alphabetically."
    #[test]
    fn aaaaa_bbb_z_y_x_is_real() {
        assert_eq!(expected_checksum("aaaaabbbzyx"), "abxyz");
        assert_eq!(real_sector_sum("aaaaa-bbb-z-y-x-123[abxyz]").unwrap(), 123);
    }

    /// Statement: "`a-b-c-d-e-f-g-h-987[abcde]` is a real room because
    /// although the letters are all tied (1 of each), the first five are
    /// listed alphabetically."
    #[test]
    fn all_tied_uses_alphabetical_first_five() {
        assert_eq!(expected_checksum("abcdefgh"), "abcde");
        assert_eq!(real_sector_sum("a-b-c-d-e-f-g-h-987[abcde]").unwrap(), 987);
    }

    /// Statement: "`not-a-real-room-404[oarel]` is a real room."
    #[test]
    fn not_a_real_room_is_real() {
        assert_eq!(expected_checksum("notarealroom"), "oarel");
        assert_eq!(real_sector_sum("not-a-real-room-404[oarel]").unwrap(), 404);
    }

    /// Statement: "`totally-real-room-200[decoy]` is not."
    #[test]
    fn totally_real_room_is_decoy() {
        let room = rooms("totally-real-room-200[decoy]").unwrap().pop().unwrap();
        assert_ne!(expected_checksum(&letters_of(&room.name)), "decoy");
        assert_eq!(real_sector_sum("totally-real-room-200[decoy]").unwrap(), 0);
    }

    /// Statement: "Of the real rooms from the list above, the sum of their
    /// sector IDs is 1514." (123 + 987 + 404)
    #[test]
    fn statement_list_sum_is_1514() {
        let input = "aaaaa-bbb-z-y-x-123[abxyz]\n\
                     a-b-c-d-e-f-g-h-987[abcde]\n\
                     not-a-real-room-404[oarel]\n\
                     totally-real-room-200[decoy]\n";
        assert_eq!(real_sector_sum(input).unwrap(), 1514);
    }

    /// A three-way count tie at the top breaks alphabetically (w, x, z),
    /// then the remaining count-1 letters by alphabet again (p before y):
    /// w,z,x twice each; p,y once.
    #[test]
    fn tie_is_broken_by_alphabetization() {
        assert_eq!(expected_checksum("wzxwzxpy"), "wxzpy");
    }

    /// Names with fewer than five distinct letters yield a shorter string,
    /// so such rooms can never match a five-letter checksum (always decoys).
    #[test]
    fn fewer_than_five_distinct_letters_never_match() {
        assert_eq!(expected_checksum("wzxwzxy"), "wxzy");
        assert_eq!(real_sector_sum("ww-ww-1[xxxxx]").unwrap(), 0);
    }

    /// Dashes separate name chunks but are never counted as letters.
    #[test]
    fn dashes_are_not_counted() {
        let room = rooms("abcd-efgh-1[abcde]").unwrap().pop().unwrap();
        assert_eq!(letters_of(&room.name), "abcdefgh");
        assert!(is_real(&room));
    }

    /// Statement Part Two example (independently cross-checked):
    /// "the real name for `qzmt-zixmtkozy-ivhz-343` is 'very encrypted
    /// name'." Its expected checksum is `[zimth]`, so the full record is a
    /// REAL room whose decrypted name carries no "north pole".
    #[test]
    fn part_two_statement_example_decrypts() {
        assert_eq!(
            decrypt_name("qzmt-zixmtkozy-ivhz", 343),
            "very encrypted name"
        );
        assert!(is_real(
            &rooms("qzmt-zixmtkozy-ivhz-343[zimth]").unwrap().pop().unwrap()
        ));
        assert_eq!(northpole_sector("qzmt-zixmtkozy-ivhz-343[zimth]").unwrap(), None);
    }

    /// Forward rotation wraps past Z back to A ("Z becomes A"): shifting by
    /// one turns z into a; sectors reduce mod 26 so 27 == 1.
    #[test]
    fn rotation_wraps_and_reduces_mod_26() {
        assert_eq!(decrypt_name("b", 26), "b"); // full cycle -> unchanged
        assert_eq!(decrypt_name("a", 27), "b");
        assert_eq!(decrypt_name("z", 1), "a");
    }

    /// Only REAL rooms count: a decoy record whose name would also decrypt
    /// to a North Pole storeroom must be ignored in favour of the genuine
    /// one's sector ID. Constructed from plaintext via inverse rotation.
    #[test]
    fn northpole_search_only_considers_real_rooms() {
        // Encrypt "north pole objects" forward by s => use inverse when
        // building the fixture, i.e. rotate each letter BACKWARD by s.
        fn encrypt(plain: &str, sector: u64) -> String {
            let shift = (sector % 26) as i32;
            plain
                .chars()
                .map(|c| {
                    if c == ' ' {
                        '-'
                    } else {
                        char::from(b'a' + ((c as i32 - b'a' as i32 - shift).rem_euclid(26)) as u8)
                    }
                })
                .collect()
        }
        let plain = "north pole objects";
        let s: u64 = 999;
        let enc = encrypt(plain, s);
        let letters = letters_of(&enc);
        let check = expected_checksum(&letters);
        let good = format!("{enc}-{s}[{check}]");
        let bad = format!("{enc}-{s}[zzzzz]"); // wrong checksum -> decoy

        assert_eq!(decrypt_name(&enc, s), plain);
        // Real record present: found with its own sector id.
        assert_eq!(northpole_sector(&good).unwrap(), Some(s));
        // Same text under a fake checksum: filtered out as a decoy.
        assert_eq!(northpole_sector(&bad).unwrap(), None);
    }

    /// The target may also appear as ONE word ("northpole"), as the actual
    /// storeroom does — both spellings must match. Independently verified:
    /// this line is REAL (its `[chsfb]` matches) and decrypts to
    /// "northpole object storage".
    #[test]
    fn northpole_compact_spelling_matches() {
        let line = "bcfhvdczs-cpxsqh-ghcfous-324[chsfb]";
        let room = rooms(line).unwrap().pop().unwrap();
        assert!(is_real(&room));
        assert_eq!(decrypt_name(&room.name, room.sector_id), "northpole object storage");
        assert_eq!(northpole_sector(line).unwrap(), Some(324));
    }

    /// Malformed lines are reported, not silently dropped.
    #[test]
    fn malformed_lines_error() {
        assert!(rooms("no-brackets-1").is_err());
        assert!(rooms("no-id[abcde]").is_err());
        assert!(rooms("ba2d-name-1[abcde]").is_err());
        assert!(rooms("UPPER-case-1[abcde]").is_err());
    }

    /// Empty input has no real rooms, hence sum zero.
    #[test]
    fn empty_input_sums_to_zero() {
        assert_eq!(real_sector_sum("").unwrap(), 0);
    }
}