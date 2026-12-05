//! Day 10: Balance Bots
//!
//! Re-derived from the live statement (fetched 2026-12-05): many bots pass
//! numbered microchips along. A bot acts only when it holds two chips and
//! then sends its LOWER chip somewhere and its HIGHER chip somewhere else;
//! destinations are other bots or numbered "output" bins. Instructions come
//! in exactly two shapes:
//!   value 5 goes to bot 2
//!   bot 2 gives low to bot 1 and high to bot 0
//! Worked example (verbatim in the statement): three feeds (5->bot 2,
//! 3->bot 1, 2->bot 2) plus three give-rules end with output 0 holding 5,
//! output 1 holding 2, output 2 holding 3, and "bot number 2 is responsible
//! for comparing value-5 microchips with value-2 microchips".
//! Question, Part One: "what is the number of the bot that is responsible
//! for comparing value-61 microchips with value-17 microchips?" (no worked
//! example for the general question; the example above compares 5 and 2.)
//! Part Two (revealed after Part One, fetched 2026-12-05): "What do you get
//! if you multiply together the values of one chip in each of outputs 0, 1,
//! and 2?" No further examples; the same simulation yields the bins.

use std::collections::{HashMap, VecDeque};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dest {
    Bot(u32),
    Output(u32),
}

type Rules = HashMap<u32, (Dest, Dest)>;
type Feeds = Vec<(u32, u32)>; // (chip value, receiving bot), input order

fn dest(kind: &str, num: &str) -> Dest {
    let n: u32 = num.parse().expect("destination must be a number");
    match kind {
        "bot" => Dest::Bot(n),
        "output" => Dest::Output(n),
        other => panic!("bad destination kind `{other}`"),
    }
}

/// Split the instruction lines into per-bot routing rules and the initial
/// chip deliveries in the order they appear in the file.
fn parse(input: &str) -> (Rules, Feeds) {
    let mut rules = Rules::new();
    let mut feeds = Vec::new();
    for line in input.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        match t.first().copied() {
            Some("value") => {
                assert_eq!(
                    t.get(2..5),
                    Some(&["goes", "to", "bot"][..]),
                    "unexpected value line: {line}"
                );
                feeds.push((t[1].parse().unwrap(), t[5].parse().unwrap()));
            }
            Some("bot") => {
                for (i, w) in [
                    (2, "gives"),
                    (3, "low"),
                    (4, "to"),
                    (7, "and"),
                    (8, "high"),
                    (9, "to"),
                ] {
                    assert_eq!(t[i], w, "malformed rule line: {line}");
                }
                let who: u32 = t[1].parse().unwrap();
                let low = dest(t[5], t[6]);
                let high = dest(t[10], t[11]);
                rules.insert(who, (low, high));
            }
            _ => panic!("unrecognized line: {line}"),
        }
    }
    (rules, feeds)
}

/// Drive the factory until everything settles. Returns the bot that at some
/// point compared `watch_low` against `watch_high` (if any did) plus the
/// final contents of each output bin.
fn run(rules: &Rules, feeds: &Feeds, watch_low: u32, watch_high: u32) -> (Option<u32>, HashMap<u32, u32>) {
    let (a, b) = (watch_low.min(watch_high), watch_low.max(watch_high));
    let mut inbox: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut queue: VecDeque<(u32, u32)> = feeds.iter().map(|&(v, b)| (b, v)).collect();
    let mut outputs: HashMap<u32, u32> = HashMap::new();
    let mut comparator: Option<u32> = None;
    while let Some((bot, chip)) = queue.pop_front() {
        let chips = inbox.entry(bot).or_default();
        chips.push(chip);
        if chips.len() != 2 {
            continue;
        }
        let (x, y) = (chips.pop().unwrap(), chips.pop().unwrap());
        let (lo, hi) = (x.min(y), x.max(y));
        if lo == a && hi == b {
            comparator = Some(bot);
        }
        let (d_lo, d_hi) = rules
            .get(&bot)
            .expect("bot with no rule received two chips");
        match *d_lo {
            Dest::Bot(x) => queue.push_back((x, lo)),
            Dest::Output(o) => {
                outputs.insert(o, lo);
            }
        }
        match *d_hi {
            Dest::Bot(x) => queue.push_back((x, hi)),
            Dest::Output(o) => {
                outputs.insert(o, hi);
            }
        }
    }
    (comparator, outputs)
}

fn load_input() -> String {
    let here = env::current_dir().ok();
    let manifest: Option<PathBuf> = env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
    let candidates: Vec<Option<PathBuf>> = vec![
        Some(PathBuf::from("input.txt")),
        manifest.map(|m| m.join("input.txt")),
        here.map(|d| d.join("input.txt")),
    ];
    for candidate in &candidates {
        if let Some(path) = candidate {
            if let Ok(text) = fs::read_to_string(path) {
                return text.trim_end().to_string();
            }
        }
    }
    eprintln!("input.txt not found (tried cwd and CARGO_MANIFEST_DIR)");
    process::exit(1);
}

fn main() {
    let input = load_input();
    let (rules, feeds) = parse(&input);
    let (bot, outputs) = run(&rules, &feeds, 61, 17);
    println!(
        "Part A (bot comparing 61 and 17) : {}",
        bot.expect("no bot ever compared the watched pair")
    );
    let product: u32 = [0u32, 1, 2]
        .into_iter()
        .map(|k| *outputs.get(&k).unwrap_or_else(|| panic!("output {k} never filled")))
        .product();
    println!("Part B (product of chips in outputs 0, 1 and 2) : {product}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The single worked example printed in the statement, verbatim.
    const STATEMENT_EXAMPLE: &str = "\
value 5 goes to bot 2
bot 2 gives low to bot 1 and high to bot 0
value 3 goes to bot 1
bot 1 gives low to output 1 and high to bot 0
bot 0 gives low to output 2 and high to output 0
value 2 goes to bot 2";

    #[test]
    fn statement_comparator_bot() {
        let (rules, feeds) = parse(STATEMENT_EXAMPLE);
        // Statement: "bot number 2 is responsible for comparing value-5
        // microchips with value-2 microchips."
        let (bot, _) = run(&rules, &feeds, 5, 2);
        assert_eq!(bot, Some(2));
    }

    #[test]
    fn statement_final_outputs() {
        let (rules, feeds) = parse(STATEMENT_EXAMPLE);
        // Statement: "output bin 0 contains a value-5 microchip, output bin
        // 1 contains a value-2 microchip, and output bin 2 contains a
        // value-3 microchip."
        let (_, outputs) = run(&rules, &feeds, 61, 17);
        assert_eq!(outputs.get(&0).copied(), Some(5));
        assert_eq!(outputs.get(&1).copied(), Some(2));
        assert_eq!(outputs.get(&2).copied(), Some(3));
        // Under the Part Two question, that final state implies the product
        // of one chip from each of outputs 0, 1 and 2.
        let product = [0u32, 1, 2]
            .iter()
            .copied()
            .map(|k| *outputs.get(&k).expect("statement fills bins 0-2"))
            .product::<u32>();
        assert_eq!(product, 30);
    }
}