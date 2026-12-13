use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn parse_passports(input: &str) -> Vec<HashMap<String, String>> {
    input
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            block
                .split_whitespace()
                .filter_map(|pair| pair.split_once(':'))
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        })
        .collect()
}

const REQUIRED: [&str; 7] = ["byr", "iyr", "eyr", "hgt", "hcl", "ecl", "pid"];

/// Part A: passports with all required fields present (cid optional).
fn count_valid(passports: &[HashMap<String, String>]) -> usize {
    passports
        .iter()
        .filter(|p| REQUIRED.iter().all(|k| p.contains_key(*k)))
        .count()
}

fn year_in_range(v: &str, lo: u32, hi: u32) -> bool {
    v.len() == 4 && v.parse::<u32>().map(|y| y >= lo && y <= hi).unwrap_or(false)
}

fn valid_byr(v: &str) -> bool {
    year_in_range(v, 1920, 2002)
}
fn valid_iyr(v: &str) -> bool {
    year_in_range(v, 2010, 2020)
}
fn valid_eyr(v: &str) -> bool {
    year_in_range(v, 2020, 2030)
}

fn valid_hgt(v: &str) -> bool {
    if let Some(n) = v.strip_suffix("cm") {
        n.parse::<u32>().map(|h| (150..=193).contains(&h)).unwrap_or(false)
    } else if let Some(n) = v.strip_suffix("in") {
        n.parse::<u32>().map(|h| (59..=76).contains(&h)).unwrap_or(false)
    } else {
        false
    }
}

fn valid_hcl(v: &str) -> bool {
    let Some(hex) = v.strip_prefix('#') else { return false };
    hex.len() == 6 && hex.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

fn valid_ecl(v: &str) -> bool {
    matches!(v, "amb" | "blu" | "brn" | "gry" | "grn" | "hzl" | "oth")
}

fn valid_pid(v: &str) -> bool {
    v.len() == 9 && v.chars().all(|c| c.is_ascii_digit())
}

fn valid_field(key: &str, value: &str) -> bool {
    match key {
        "byr" => valid_byr(value),
        "iyr" => valid_iyr(value),
        "eyr" => valid_eyr(value),
        "hgt" => valid_hgt(value),
        "hcl" => valid_hcl(value),
        "ecl" => valid_ecl(value),
        "pid" => valid_pid(value),
        _ => true, // cid and anything else ignored
    }
}

/// Part B: passports with all required fields present AND valid.
fn count_valid_strict(passports: &[HashMap<String, String>]) -> usize {
    passports
        .iter()
        .filter(|p| {
            REQUIRED.iter().all(|k| match p.get(*k) {
                Some(v) => valid_field(k, v),
                None => false,
            })
        })
        .count()
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let passports = parse_passports(&input);
    println!("Part A (passports with all required fields) : {}", count_valid(&passports));
    println!("Part B (passports with valid field values) : {}", count_valid_strict(&passports));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
ecl:gry pid:860033327 eyr:2020 hcl:#fffffd
byr:1937 iyr:2017 cid:147 hgt:183cm

iyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884
hcl:#cfa07d byr:1929

hcl:#ae17e1 iyr:2013
eyr:2024
ecl:brn pid:760753108 byr:1931
hgt:179cm

hcl:#cfa07d eyr:2025 pid:166559648
iyr:2011 ecl:brn hgt:59in
";

    #[test]
    fn part_a_example() {
        assert_eq!(count_valid(&parse_passports(EXAMPLE)), 2);
    }

    #[test]
    fn part_b_field_examples() {
        // Values listed verbatim in the part-two statement.
        assert!(valid_byr("2002"));
        assert!(!valid_byr("2003"));
        assert!(valid_hgt("60in"));
        assert!(valid_hgt("190cm"));
        assert!(!valid_hgt("190in"));
        assert!(!valid_hgt("190"));
        assert!(valid_hcl("#123abc"));
        assert!(!valid_hcl("#123abz"));
        assert!(!valid_hcl("123abc"));
        assert!(valid_ecl("brn"));
        assert!(!valid_ecl("wat"));
        assert!(valid_pid("000000001"));
        assert!(!valid_pid("0123456789"));
    }

    #[test]
    fn part_b_passport_examples() {
        let invalid = "\
eyr:1972 cid:100
hcl:#18171d
ecl:amb
hgt:170
pid:186cm
iyr:2018
byr:1926

iyr:2019
hcl:#602927
eyr:1967
hgt:170cm
ecl:grn
pid:012533040
byr:1946

hcl:dab227
iyr:2012
ecl:brn
hgt:182cm
pid:021572410
eyr:2020
byr:1992
cid:277

hgt:59cm
ecl:zzz
eyr:2038
hcl:74454a
iyr:2023
pid:3556412378
byr:2007
";
        let valid = "\
pid:087499704
hgt:74in
ecl:grn
iyr:2012
eyr:2030
byr:1980
hcl:#623a2f

eyr:2029
ecl:blu
cid:129
byr:1989
iyr:2014
pid:896056539
hcl:#a97842
hgt:165cm

hcl:#888785
hgt:164cm
byr:2001
iyr:2015
cid:88
pid:545766238
ecl:hzl
eyr:2022
iyr:2010
hgt:158cm
hcl:#b6652a
ecl:blu
byr:1944
eyr:2021
pid:093154719
";
        assert_eq!(count_valid_strict(&parse_passports(invalid)), 0);
        assert_eq!(count_valid_strict(&parse_passports(valid)), 3);
    }
}