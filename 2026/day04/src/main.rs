use std::env;
use std::fs;

/// Fewest printer instructions needed to reproduce one damaged barcode.
///
/// Instructions of length k repeat, so position i holds S[i % k]. Such an S
/// exists iff, for every residue class r mod k, all fixed colors in that
/// class agree (unassigned positions fill in freely). Scan k = 1..=n.
fn min_instructions(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    let n = chars.len();
    for k in 1..=n {
        let mut seen: Vec<Option<char>> = vec![None; k];
        let mut ok = true;
        for (i, &c) in chars.iter().enumerate() {
            if c == '?' {
                continue;
            }
            match seen[i % k] {
                None => seen[i % k] = Some(c),
                Some(d) if d != c => {
                    ok = false;
                    break;
                }
                _ => {}
            }
        }
        if ok {
            return k;
        }
    }
    n
}

/// Total instruction count over the whole barcode list.
fn total_instructions(input: &str) -> u64 {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(min_instructions)
        .map(|k| k as u64)
        .sum()
}

/// The document is actually ONE barcode: strip the newlines, then find the
/// fewest instructions for the single giant result.
fn min_instructions_single_barcode(input: &str) -> usize {
    let bar: String = input.chars().filter(|&c| c != '\n' && c != '\r').collect();
    min_instructions(&bar)
}

fn load_input() -> String {
    for dir in ["", env!("CARGO_MANIFEST_DIR")] {
        let path = format!("{dir}input.txt");
        if let Ok(s) = fs::read_to_string(path) {
            return s;
        }
    }
    eprintln!("error: no input.txt found (looked in cwd and manifest dir)");
    std::process::exit(1);
}

fn main() {
    let input = load_input();
    println!(
        "Part A (fewest instructions per barcode, summed): {}",
        total_instructions(&input)
    );
    println!(
        "Part B (one giant barcode after removing the newlines): {}",
        min_instructions_single_barcode(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";

    #[test]
    fn example_total_is_sixteen() {
        assert_eq!(total_instructions(EXAMPLE), 16);
    }

    #[test]
    fn example_individual_values() {
        assert_eq!(min_instructions("rgbrgbrgbr"), 3);
        assert_eq!(min_instructions("?rv"), 2);
        assert_eq!(min_instructions("o??v???y"), 5);
        assert_eq!(min_instructions("??bg?v??"), 4);
        assert_eq!(min_instructions("??b?????"), 1);
        assert_eq!(min_instructions("???"), 1);
    }

    const PART_B_DOC: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";

    #[test]
    fn part_b_example_is_sixteen() {
        assert_eq!(min_instructions_single_barcode(PART_B_DOC), 16);
    }

    #[test]
    fn part_b_joined_barcode_matches_direct_value() {
        let joined: String = PART_B_DOC.replace('\n', "");
        assert_eq!(min_instructions(&joined), 16);
    }
}