use std::collections::HashSet;
use std::env;
use std::fs;

/// One microwave button parsed from its `[...]` label.
#[derive(Debug, Clone)]
enum Button {
    Append(u128),
    Mul(u128),
    Div(u128),
    /// Replaces every occurrence of the digit string of `from` with that of
    /// `to` in the displayed value's decimal representation (leading zeros
    /// vanish when parsing back).
    Replace(u128, u128),
    Oct,
    Bksp,
}

fn parse_button(label: &str) -> Option<Button> {
    let body = label.trim().trim_start_matches('[').trim_end_matches(']');
    match body {
        "oct" => Some(Button::Oct),
        "bksp" => Some(Button::Bksp),
        _ if body.starts_with('*') => Some(Button::Mul(parse_num(&body[1..])?)),
        _ if body.starts_with('/') => Some(Button::Div(parse_num(&body[1..])?)),
        _ if body.contains("->") => {
            let (a, b) = body.split_once("->")?;
            Some(Button::Replace(parse_num(a)?, parse_num(b)?))
        }
        _ => Some(Button::Append(parse_num(body)?)),
    }
}

fn parse_num(s: &str) -> Option<u128> {
    s.trim().parse().ok()
}

/// Largest value the four-digit safety cap allows on screen.
const CAP: u128 = 9999;

fn raw_apply(value: u128, button: &Button) -> u128 {
    match button {
        // Appending the digits of A; when showing 0 the value is replaced,
        // which value * 10^digits + A already yields for 0.
        Button::Append(a) => {
            let scale = 10u128.pow(a.to_string().len() as u32);
            value.saturating_mul(scale).saturating_add(*a)
        }
        Button::Mul(a) => value.saturating_mul(*a),
        Button::Div(a) => value / a,
        Button::Replace(from, to) => {
            let f = from.to_string();
            let t = to.to_string();
            let next = value.to_string().replace(&f, &t);
            next.parse().unwrap_or(0)
        }
        Button::Oct => {
            let mut v = value;
            let mut digits = Vec::new();
            loop {
                digits.push(b'0' + (v & 7) as u8);
                v >>= 3;
                if v == 0 {
                    break;
                }
            }
            digits.reverse();
            std::str::from_utf8(&digits).unwrap().parse().unwrap()
        }
        Button::Bksp => value / 10,
    }
}

/// One press with the four-digit safety feature: a result above `cap` leaves
/// the displayed value unchanged.
fn capped_apply(value: u128, button: &Button, cap: u128) -> u128 {
    let w = raw_apply(value, button);
    if w > cap {
        value
    } else {
        w
    }
}

/// Every value reachable with at most `max_presses` button presses starting
/// from the screen showing 0, each distinct value counted once.
fn reachable(buttons: &[Button], max_presses: usize) -> HashSet<u128> {
    let mut all = HashSet::new();
    let mut frontier: Vec<u128> = vec![0];
    for _ in 0..=max_presses {
        all.extend(frontier.iter().copied());
        if frontier.is_empty() {
            break;
        }
        let mut next: Vec<u128> = Vec::new();
        let mut seen: HashSet<u128> = HashSet::new();
        for &v in &frontier {
            for b in buttons {
                let w = raw_apply(v, b);
                if seen.insert(w) {
                    next.push(w);
                }
            }
        }
        frontier = next;
    }
    all
}

/// Every value reachable under the four-digit safety cap with an
/// unrestricted number of presses: the smallest set containing 0 that is
/// closed under all buttons, found by fixed-point expansion.
fn reachable_capped(buttons: &[Button], cap: u128) -> HashSet<u128> {
    let mut all = HashSet::new();
    let mut frontier: Vec<u128> = vec![0];
    while !frontier.is_empty() {
        let mut next: Vec<u128> = Vec::new();
        let mut seen: HashSet<u128> = HashSet::new();
        for &v in &frontier {
            if !all.insert(v) {
                continue;
            }
            for b in buttons {
                let w = capped_apply(v, b, cap);
                if seen.insert(w) {
                    next.push(w);
                }
            }
        }
        frontier = next;
    }
    all
}

fn buttons_from(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .filter_map(|tok| {
            let t = tok.trim().trim_start_matches('>').trim_end_matches('>').trim();
            if !t.is_empty() && t.starts_with('[') {
                parse_button(t)
            } else {
                None
            }
        })
        .collect()
}

/// Part One: sum of every value reachable with at most three presses.
fn part_one_sum(input: &str) -> u128 {
    reachable(&buttons_from(input), 3).iter().sum()
}

/// Part Two: sum of every value the four-digit screen can ever show.
fn part_two_sum(input: &str) -> u128 {
    reachable_capped(&buttons_from(input), CAP).iter().sum()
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
        "Part A (sum of values reachable with at most 3 button presses): {}",
        part_one_sum(&input)
    );
    println!(
        "Part B (sum of every value the four-digit screen can show): {}",
        part_two_sum(&input)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example_sum_is_4268() {
        assert_eq!(part_one_sum(EXAMPLE), 4268);
    }

    #[test]
    fn example_every_statement_number_is_reachable() {
        let got = reachable(&parse_all(EXAMPLE), 3);
        for n in [
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
            999,
        ] {
            assert!(got.contains(&(n as u128)), "{n} missing");
        }
        assert_eq!(got.len(), 22);
    }

    #[test]
    fn part_two_example_sum_is_35332647() {
        assert_eq!(part_two_sum(EXAMPLE), 35332647);
    }

    #[test]
    fn cap_blocks_overflow_presses_but_not_exact_four_digits() {
        // Statement: [2] at 4096 -> 8192; at 8192 it does nothing.
        let mul2 = Button::Mul(2);
        assert_eq!(capped_apply(4096, &mul2, CAP), 8192);
        assert_eq!(capped_apply(8192, &mul2, CAP), 8192);
    }

    #[test]
    fn oct_of_large_four_digit_value_is_blocked_by_cap() {
        // Octal of 9999 is 23737 — five digits — so the press no-ops.
        assert_eq!(capped_apply(9999, &Button::Oct, CAP), 9999);
        // Octal of 512 is exactly 1000 — still four digits, allowed.
        assert_eq!(capped_apply(512, &Button::Oct, CAP), 1000);
    }

    #[test]
    fn capped_set_is_closed_under_buttons() {
        let buttons = parse_all(EXAMPLE);
        let all = reachable_capped(&buttons, CAP);
        for v in &all {
            for b in &buttons {
                let w = capped_apply(*v, b, CAP);
                assert!(all.contains(&w), "not closed at {v} with {:?}", b);
            }
        }
    }

    #[test]
    fn oct_wraps_twice() {
        let b = Button::Oct;
        assert_eq!(raw_apply(123, &b), 173);
        assert_eq!(raw_apply(173, &b), 255);
    }

    #[test]
    fn bksp_falls_to_zero_and_stays() {
        let b = Button::Bksp;
        assert_eq!(raw_apply(26, &b), 2);
        assert_eq!(raw_apply(2, &b), 0);
        assert_eq!(raw_apply(0, &b), 0);
    }

    #[test]
    fn replace_on_zero_substitutes() {
        assert_eq!(raw_apply(101, &Button::Replace(1, 8)), 808);
        assert_eq!(raw_apply(0, &Button::Replace(0, 8)), 8);
    }

    #[test]
    fn append_replaces_zero_then_grows() {
        assert_eq!(raw_apply(0, &Button::Append(3)), 3);
        assert_eq!(raw_apply(3, &Button::Append(3)), 33);
    }

    fn parse_all(input: &str) -> Vec<Button> {
        input
            .split_whitespace()
            .filter_map(parse_button)
            .collect()
    }
}