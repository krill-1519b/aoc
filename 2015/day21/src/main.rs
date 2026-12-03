//! Day 21: RPG Simulator 20XX.
//!
//! Player and boss alternate turns, player first; a combatant at or below 0
//! hit points loses. Damage per hit = attacker's damage score minus the
//! defender's armor score, floored at 1. The player starts with 100 hit
//! points, zero damage/armor, and buys exactly one weapon, at most one
//! armor piece, and 0-2 distinct rings (the shop stocks one of each) within
//! whatever gold it takes. Part One asks for the least total gold spent over
//! loadouts whose simulated fight leaves the player standing; Part Two keeps
//! the other rules unchanged ("he still only has one of each item", same
//! fight rules) and asks for the MOST gold spendable while still LOSING.
//! Every legal equipment set is deterministic, so plain enumeration over the
//! catalogue (5 weapons x 6 armor slots x 22 ring choices = 660 fights)
//! settles both questions.

use std::env;
use std::fs;

/// Player starting hit points.
const PLAYER_HIT_POINTS: i64 = 100;

/// Shop inventory entries as (cost, damage, armor), re-derived line by line
/// from the live statement table. Exactly one weapon must be bought, at most
/// one armor piece, at most two *distinct* rings.
const WEAPONS: &[(u32, u32, u32)] = &[
    (8, 4, 0),   // Dagger
    (10, 5, 0),  // Shortsword
    (25, 6, 0),  // Warhammer
    (40, 7, 0),  // Longsword
    (74, 8, 0),  // Greataxe
];

const ARMORS: &[(u32, u32, u32)] = &[
    (13, 0, 1),  // Leather
    (31, 0, 2),  // Chainmail
    (53, 0, 3),  // Splintmail
    (75, 0, 4),  // Bandedmail
    (102, 0, 5), // Platemail
];

const RINGS: &[(u32, u32, u32)] = &[
    (25, 1, 0),  // Damage +1
    (50, 2, 0),  // Damage +2
    (100, 3, 0), // Damage +3
    (20, 0, 1),  // Defense +1
    (40, 0, 2),  // Defense +2
    (80, 0, 3),  // Defense +3
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Combatant {
    hit_points: i64,
    damage: u32,
    armor: u32,
}

/// Parse the raw input: labelled `Hit Points:` / `Damage:` / `Armor:` lines.
fn parse_stats(input: &str) -> Result<Combatant, String> {
    let mut c = Combatant {
        hit_points: 0,
        damage: 0,
        armor: 0,
    };
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((label, value)) = line.split_once(':') else {
            return Err(format!("unrecognised line: {line:?}"));
        };
        let value: i64 = value
            .trim()
            .parse()
            .map_err(|_| format!("value is not an integer: {line:?}"))?;
        match label.trim() {
            "Hit Points" => c.hit_points = value,
            "Damage" => c.damage = value.try_into().map_err(|_| "boss damage too large")?,
            "Armor" => c.armor = value.try_into().map_err(|_| "boss armor too large")?,
            other => return Err(format!("unknown stat label: {other:?}")),
        }
    }
    Ok(c)
}

/// Damage one combatant inflicts on another: score minus armor, at least 1.
fn strike(attacker: &Combatant, defender: &Combatant) -> i64 {
    (i64::from(attacker.damage) - i64::from(defender.armor)).max(1)
}

/// Play out the alternating fight (player strikes first). True when the
/// player stands after the fight ends — i.e. the boss reached <= 0 before
/// the player did.
fn player_wins(player: &Combatant, boss: &Combatant) -> bool {
    let mut php = player.hit_points;
    let mut bhp = boss.hit_points;
    let p_strikes = strike(player, boss);
    let b_strikes = strike(boss, player);
    loop {
        bhp -= p_strikes;
        if bhp <= 0 {
            return true;
        }
        php -= b_strikes;
        if php <= 0 {
            return false;
        }
    }
}

/// Every legal loadout as (gold spent, does the player win), covering 5
/// weapons x 6 armor slots (none included) x 22 ring choices (none / one /
/// two *distinct* rings in increasing order — the shop has a single copy of
/// each, so duplicated top rings never enter).
fn enumerate_loadouts(player_base: &Combatant, boss: &Combatant) -> Vec<(u32, bool)> {
    let n = RINGS.len();
    let mut ring_choices: Vec<(usize, usize)> = vec![(usize::MAX, usize::MAX)];
    for i in 0..n {
        ring_choices.push((i, usize::MAX));
        for j in (i + 1)..n {
            ring_choices.push((i, j));
        }
    }
    let mut out = Vec::with_capacity(WEAPONS.len() * (ARMORS.len() + 1) * ring_choices.len());
    for &(w_cost, w_dmg, w_arm) in WEAPONS {
        // No armor first, then each armor piece: at most one of them.
        for &(a_cost, a_dmg, a_arm) in
            std::iter::once(&(0u32, 0u32, 0u32)).chain(ARMORS.iter())
        {
            for &(ri, rj) in &ring_choices {
                let mut cost = w_cost + a_cost;
                let (mut rd, mut ra) = (0u32, 0u32);
                if ri != usize::MAX {
                    cost += RINGS[ri].0;
                    rd += RINGS[ri].1;
                    ra += RINGS[ri].2;
                }
                if rj != usize::MAX {
                    cost += RINGS[rj].0;
                    rd += RINGS[rj].1;
                    ra += RINGS[rj].2;
                }
                let fighter = Combatant {
                    hit_points: player_base.hit_points,
                    damage: w_dmg + a_dmg + rd,
                    armor: w_arm + a_arm + ra,
                };
                out.push((cost, player_wins(&fighter, boss)));
            }
        }
    }
    out
}

fn base_player() -> Combatant {
    Combatant {
        hit_points: PLAYER_HIT_POINTS,
        damage: 0,
        armor: 0,
    }
}

fn part_one(input: &str) -> Result<u32, String> {
    let boss = parse_stats(input)?;
    enumerate_loadouts(&base_player(), &boss)
        .into_iter()
        .filter(|(_, win)| *win)
        .map(|(cost, _)| cost)
        .min()
        .ok_or_else(|| "no loadout wins the fight".to_string())
}

/// Part Two: other rules still apply (same catalogue, same fight rules, one
/// of each item) — find the most gold spendable while still LOSING.
fn part_two(input: &str) -> Result<u32, String> {
    let boss = parse_stats(input)?;
    enumerate_loadouts(&base_player(), &boss)
        .into_iter()
        .filter(|(_, win)| !*win)
        .map(|(cost, _)| cost)
        .max()
        .ok_or_else(|| "every loadout wins the fight".to_string())
}

fn load_input() -> String {
    for dir in [env::current_dir().unwrap(), env!("CARGO_MANIFEST_DIR").into()] {
        let p = dir.join("input.txt");
        if let Ok(text) = fs::read_to_string(p) {
            return text;
        }
    }
    panic!("input.txt not found");
}

fn main() {
    let input = load_input();
    let part_a = part_one(&input).expect("part one");
    let part_b = part_two(&input).expect("part two");
    println!("Part A (least gold spent to win the fight) : {part_a}");
    println!("Part B (most gold spent to lose the fight) : {part_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn combatant(hp: i64, dmg: u32, arm: u32) -> Combatant {
        Combatant {
            hit_points: hp,
            damage: dmg,
            armor: arm,
        }
    }

    /// Statement example, re-derived turn by turn from the live page:
    /// player 8hp/5dmg/5arm vs boss 12hp/7dmg/2arm deals 3 while taking 2:
    /// boss 9, player 6, boss 6, player 4, boss 3, player 2, boss 0 -> win.
    #[test]
    fn statement_example_player_barely_wins() {
        assert!(player_wins(
            &combatant(8, 5, 5),
            &combatant(12, 7, 2)
        ));
    }

    /// Turn ordering: the player dies only if the boss's answer reaches him
    /// in the round *after* he fails to finish it. Boss 4hp/dmg 2/arm 0 vs
    /// player 3hp/dmg 2/arm 0: P->B 2 (B:2), B->P 2 (P:1), P->B 2 (B:-2) win.
    #[test]
    fn player_first_ordering_decides_close_fights() {
        assert!(player_wins(&combatant(3, 2, 0), &combatant(4, 2, 0)));
        // Same numbers but boss 5hp: P->B 2 (B:3), B->P 2 (P:1), P->B 2
        // (B:1), B->P 2 (P:-1) loss.
        assert!(!player_wins(&combatant(3, 2, 0), &combatant(5, 2, 0)));
    }

    /// Minimum-damage floor: at least 1 damage despite huge enemy armor
    /// ("if the defender had an armor score of 300, the defender would
    /// still lose 1 hit point").
    #[test]
    fn damage_never_below_one() {
        assert_eq!(
            strike(&combatant(0, 8, 0), &combatant(0, 0, 300)),
            1
        );
    }

    /// Catalogue cross-checked against the statement price/stat table.
    #[test]
    fn catalogue_matches_statement_prices_and_stats() {
        let expected_weapons = [(8, 4), (10, 5), (25, 6), (40, 7), (74, 8)];
        for (w, (c, d)) in WEAPONS.iter().zip(expected_weapons) {
            assert_eq!((w.0, w.1), (c, d));
        }
        let expected_armors = [(13, 1), (31, 2), (53, 3), (75, 4), (102, 5)];
        for (a, (c, s)) in ARMORS.iter().zip(expected_armors) {
            assert_eq!((a.0, a.2), (c, s));
        }
        let expected_rings = [
            (25, 1, 0),
            (50, 2, 0),
            (100, 3, 0),
            (20, 0, 1),
            (40, 0, 2),
            (80, 0, 3),
        ];
        for (r, e) in RINGS.iter().zip(expected_rings) {
            assert_eq!(*r, e);
        }
    }

    /// End-to-end parse over the statement-example numbers.
    #[test]
    fn parses_stat_lines() {
        assert_eq!(
            parse_stats("Hit Points: 12\nDamage: 7\nArmor: 2\n").unwrap(),
            combatant(12, 7, 2)
        );
    }

    /// Hand-walked economy cases around the enumeration: dagger (8g, 4 dmg)
    /// beats boss 12hp/4dmg/0 arm: kills in 3 hits (boss answers twice,
    /// 92 left). Cheaper single-slot wins are impossible (dagger is the
    /// cheapest item full stop), so least-gold here must be 8.
    #[test]
    fn dagger_is_the_floor_price_against_a_weak_boss() {
        let text = "Hit Points: 12\nDamage: 4\nArmor: 0";
        assert_eq!(part_one(text).unwrap(), 8);
    }

    /// Enumeration exhausts exactly the legal set: 5 weapons x 6 armor slots
    /// (incl. none) x 22 ring choices (none / one / two distinct) = 660.
    #[test]
    fn loadout_count_matches_legal_combinations() {
        let boss = combatant(10, 5, 0);
        let out = enumerate_loadouts(&base_player(), &boss);
        assert_eq!(out.len(), WEAPONS.len() * (ARMORS.len() + 1) * 22);
    }

    /// Part Two probe: against a 1400hp / 8dmg / 0arm boss even the best
    /// legal buys lose — the two top-ring contenders under platemail are
    /// Damage+3+Defense+3 (11 dmg, 8 arm -> 1 answer/hit over
    /// ceil(1400/11)=128 rounds, 127 fatal answers) and Damage+3+Damage+2
    /// (13 dmg, 5 arm -> 3 answers/hit over ceil(1400/13)=108 rounds,
    /// 321 answers); every other build is dominated by one of these. So
    /// EVERY loadout loses and the answer is the maximum possible spend,
    /// greataxe + platemail + Damage+3 + Defense+3 = 74+102+100+80 = 356.
    #[test]
    fn every_loss_caps_at_full_catalogue_spend() {
        let text = "Hit Points: 1400\nDamage: 8\nArmor: 0";
        assert_eq!(part_two(text).unwrap(), 356);
        assert!(part_one(text).is_err());
    }

    /// Against the statement-example boss (12hp/7dmg/2arm) the weakest
    /// legal build still deals at least 2 per round (dagger 4 - armor 2),
    /// needing at most 6 killing rounds with at most 5 answers of max 7 —
    /// 35 taken, far below 100 — so every loadout wins and part two has
    /// no losing spend to report.
    #[test]
    fn example_boss_defeats_even_the_poor_builds() {
        let text = "Hit Points: 12\nDamage: 7\nArmor: 2";
        assert!(part_two(text).is_err());
        // ...and cheaply at that: the same walk shows dagger alone wins,
        // so part one floors at 8 there too.
        assert_eq!(part_one(text).unwrap(), 8);
    }
}