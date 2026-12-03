//! Day 22: Wizard Simulator 20XX.
//!
//! The wizard player and the boss alternate turns; the player strikes first
//! in Part One and the boss strikes first in Part Two. The first combatant
//! at or below 0 hit points loses, and on a player turn with no spell left
//! that can be afforded the player also loses. Starting stats: 50 hit
//! points and 500 mana with no maximum. Spell costs and effects are
//! re-derived from the live statement bullets: Magic Missile 53 mana for 4
//! damage, Drain 73 mana for 2 damage plus 2 hit points healed, Shield 113
//! mana starting an effect lasting 6 turns that adds 7 armor (boss damage
//! is floored at 1 per hit), Poison 173 mana starting an effect lasting 6
//! turns dealing 3 damage to the boss at the start of each turn, and
//! Recharge 229 mana starting an effect lasting 5 turns granting 101 mana
//! at the start of each turn. Effects apply at the start of every turn
//! (player's and boss's alike) before the acting side does anything, then
//! count down by one and end upon reaching zero; a spell may not be re-cast
//! while its effect is active, though it may be started on the same turn it
//! ends. Both parts ask for the least total mana spent (the sum of spell
//! costs cast; Recharge grants never subtract from the spend) over spell
//! scripts that win the fight, so memoized search over (hit points, mana,
//! boss HP, the three effect timers, whose turn) minimizing remaining spend
//! along winning continuations settles both questions. A winning script can
//! never visit the same position twice, because removing the repeated loop
//! keeps the win strictly cheaper, so re-encountering an in-progress key
//! certifies that branch as unwinnable.

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Player starting hit points.
const PLAYER_HIT_POINTS: i64 = 50;

/// Player starting mana; there is no maximum in play.
const PLAYER_MANA: i64 = 500;

/// Ceiling applied to mana purely to keep memo keys bounded: any winning
/// continuation needs far less than this much mana available.
const MANA_CAP: i64 = 5000;

const SHIELD_TURNS: u8 = 6;
const SHIELD_ARMOR: i64 = 7;
const POISON_TURNS: u8 = 6;
const POISON_DAMAGE: i64 = 3;
const RECHARGE_TURNS: u8 = 5;
const RECHARGE_MANA: i64 = 101;

/// Sentinel: no continuation from this position wins.
const NO_WIN: i64 = i64::MAX / 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Spell {
    Missile,
    Drain,
    Shield,
    Poison,
    Recharge,
}

const SPELLS: [Spell; 5] = [
    Spell::Missile,
    Spell::Drain,
    Spell::Shield,
    Spell::Poison,
    Spell::Recharge,
];

/// Mana cost of each spell.
fn spell_cost(spell: Spell) -> i64 {
    match spell {
        Spell::Missile => 53,
        Spell::Drain => 73,
        Spell::Shield => 113,
        Spell::Poison => 173,
        Spell::Recharge => 229,
    }
}

/// Parse the raw input: labelled `Hit Points:` / `Damage:` lines.
fn parse_stats(input: &str) -> Result<(i64, i64), String> {
    let mut hit_points: Option<i64> = None;
    let mut damage: Option<i64> = None;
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
            "Hit Points" => hit_points = Some(value),
            "Damage" => damage = Some(value),
            other => return Err(format!("unknown stat label: {other:?}")),
        }
    }
    Ok((
        hit_points.ok_or("missing Hit Points line")?,
        damage.ok_or("missing Damage line")?,
    ))
}

/// Everything that determines the fight's outcome, plus the running spend
/// so scripted replays can report what they used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct GameState {
    player_hit_points: i64,
    player_mana: i64,
    boss_hit_points: i64,
    shield: u8,
    poison: u8,
    recharge: u8,
    player_turn: bool,
    spent: i64,
}

impl GameState {
    fn fresh(
        player_hit_points: i64,
        player_mana: i64,
        boss_hit_points: i64,
        player_turn: bool,
    ) -> Self {
        Self {
            player_hit_points,
            player_mana,
            boss_hit_points,
            shield: 0,
            poison: 0,
            recharge: 0,
            player_turn,
            spent: 0,
        }
    }
}

/// Apply the start-of-turn effects (poison damages, recharge grants, all
/// timers count down); returns true while the fight stays undecided.
fn tick_effects(gs: &mut GameState) -> bool {
    if gs.poison > 0 {
        gs.boss_hit_points -= POISON_DAMAGE;
        gs.poison -= 1;
    }
    if gs.recharge > 0 {
        gs.player_mana = (gs.player_mana + RECHARGE_MANA).min(MANA_CAP);
        gs.recharge -= 1;
    }
    if gs.shield > 0 {
        gs.shield -= 1;
    }
    gs.player_hit_points > 0 && gs.boss_hit_points > 0
}

/// Cast `spell` in place; false when unaffordable or its effect already
/// runs.
fn try_cast(gs: &mut GameState, spell: Spell) -> bool {
    let slot_free = match spell {
        Spell::Shield => gs.shield == 0,
        Spell::Poison => gs.poison == 0,
        Spell::Recharge => gs.recharge == 0,
        _ => true,
    };
    let cost = spell_cost(spell);
    if !slot_free || gs.player_mana < cost {
        return false;
    }
    gs.player_mana -= cost;
    gs.spent += cost;
    match spell {
        Spell::Missile => gs.boss_hit_points -= 4,
        Spell::Drain => {
            gs.boss_hit_points -= 2;
            gs.player_hit_points += 2;
        }
        Spell::Shield => gs.shield = SHIELD_TURNS,
        Spell::Poison => gs.poison = POISON_TURNS,
        Spell::Recharge => gs.recharge = RECHARGE_TURNS,
    }
    true
}

/// Boss strike: fixed damage minus shield armor, floored at 1.
fn boss_attack_damage(gs: &GameState, boss_damage: i64) -> i64 {
    let armor = if gs.shield > 0 { SHIELD_ARMOR } else { 0 };
    (boss_damage - armor).max(1)
}

/// Advance exactly one turn: effects at its start, then the acting side
/// either takes its scripted spell (player) or attacks (boss). Returns
/// false once the fight is decided. Panics if a player turn arrives with
/// no scripted spell left.
fn scripted_turn(gs: &mut GameState, boss_damage: i64, spell: Option<Spell>) -> bool {
    if !tick_effects(gs) {
        return false;
    }
    if gs.player_turn {
        let Some(spell) = spell else {
            panic!("scripted spell sequence exhausted while fight continues");
        };
        assert!(try_cast(gs, spell), "scripted spell was illegal");
        gs.player_turn = false;
    } else {
        gs.player_hit_points -= boss_attack_damage(gs, boss_damage);
        gs.player_turn = true;
    }
    true
}

struct Solver {
    boss_damage: i64,
    memo: HashMap<u64, i64>,
    on_path: HashSet<u64>,
}

/// Memo key: timers occupy their upper bits, clamped counters fill the rest.
fn encode(gs: &GameState) -> u64 {
    let mut key = u64::from(gs.player_turn);
    key |= u64::from(gs.shield & 7) << 1;
    key |= u64::from(gs.poison & 7) << 4;
    key |= u64::from(gs.recharge & 7) << 7;
    key |= u64::from(gs.player_hit_points.clamp(0, 65535) as u16) << 10;
    key |= u64::from(gs.player_mana.clamp(0, 65535) as u16) << 26;
    key |= u64::from(gs.boss_hit_points.clamp(0, 65535) as u16) << 42;
    key
}

impl Solver {
    /// Minimum additional mana still to be spent to force a win from `gs`.
    fn min_remaining(&mut self, gs: GameState) -> i64 {
        let key = encode(&gs);
        if let Some(&cached) = self.memo.get(&key) {
            return cached;
        }
        let value = if !self.on_path.insert(key) {
            // Looping back onto an ancestor cannot improve anything (see the
            // module note): this branch never forces a win.
            NO_WIN
        } else {
            let value = self.dive(gs);
            self.on_path.remove(&key);
            value
        };
        self.memo.insert(key, value);
        value
    }

    fn dive(&mut self, mut gs: GameState) -> i64 {
        if !tick_effects(&mut gs) {
            return if gs.boss_hit_points <= 0 { 0 } else { NO_WIN };
        }
        if gs.player_turn {
            let mut best = NO_WIN;
            for spell in SPELLS {
                let mut trial = gs;
                if !try_cast(&mut trial, spell) {
                    continue;
                }
                let rest = if trial.boss_hit_points <= 0 {
                    0
                } else {
                    trial.player_turn = false;
                    self.min_remaining(trial)
                };
                if rest < NO_WIN {
                    best = best.min(spell_cost(spell) + rest);
                }
            }
            best
        } else {
            gs.player_hit_points -= boss_attack_damage(&gs, self.boss_damage);
            if gs.player_hit_points <= 0 {
                NO_WIN
            } else {
                gs.player_turn = true;
                self.min_remaining(gs)
            }
        }
    }
}

/// Least total mana spent to beat the given boss, choosing whether the
/// player or the boss strikes first.
fn least_mana_to_win(boss_hit_points: i64, boss_damage: i64, player_first: bool) -> i64 {
    let mut solver = Solver {
        boss_damage,
        memo: HashMap::new(),
        on_path: HashSet::new(),
    };
    let start =
        GameState::fresh(PLAYER_HIT_POINTS, PLAYER_MANA, boss_hit_points, player_first);
    let result = solver.min_remaining(start);
    assert!(result < NO_WIN, "boss ({boss_hit_points} hp, {boss_damage} dmg) is unbeatable");
    result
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
    let (boss_hit_points, boss_damage) = match parse_stats(&input) {
        Ok(stats) => stats,
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };
    let part_a = least_mana_to_win(boss_hit_points, boss_damage, true);
    let part_b = least_mana_to_win(boss_hit_points, boss_damage, false);
    println!("Part A (least mana spent to win the fight) : {part_a}");
    println!("Part B (least mana spent to win when the boss strikes first) : {part_b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_labelled_boss_stats() {
        assert_eq!(parse_stats("Hit Points: 51\nDamage: 9\n"), Ok((51, 9)));
        assert_eq!(parse_stats("  Hit Points: 14 \nDamage: 8"), Ok((14, 8)));
        assert!(parse_stats("Hit Points: 14\n").is_err());
        assert!(parse_stats("Defense: 14\nDamage: 8\n").is_err());
        assert!(parse_stats("Hit Points: nope\nDamage: 8\n").is_err());
        assert!(parse_stats("").is_err());
    }

    /// Replay one of the statement's worked examples and check the fight
    /// ends where the transcript says it does.
    fn replay(script: &[Spell], player_hp: i64, player_mana: i64, boss_hp: i64, boss_dmg: i64) -> GameState {
        let mut gs = GameState::fresh(player_hp, player_mana, boss_hp, true);
        let mut index = 0usize;
        loop {
            // Consume the next scripted spell only when the player acts.
            let spell = gs.player_turn.then(|| script.get(index).copied()).flatten();
            if spell.is_some() {
                index += 1;
            }
            if !scripted_turn(&mut gs, boss_dmg, spell) {
                break;
            }
        }
        assert!(gs.boss_hit_points <= 0, "worked example ended without killing the boss");
        gs
    }

    #[test]
    fn statement_example_one_beats_the_13_hp_boss() {
        let gs = replay(&[Spell::Poison, Spell::Missile], 10, 250, 13, 8);
        assert!(gs.player_hit_points > 0);
        assert_eq!(gs.player_hit_points, 2, "only one full 8-damage hit lands");
        assert_eq!(gs.spent, 173 + 53);
        assert_eq!(gs.player_mana, 250 - gs.spent);
    }

    #[test]
    fn statement_example_one_walkthrough_step_by_step() {
        let mut gs = GameState::fresh(10, 250, 13, true);
        assert!(scripted_turn(&mut gs, 8, Some(Spell::Poison)));
        // Player turn 1: poison up (timer 6), boss untouched yet.
        assert_eq!((gs.player_mana, gs.poison, gs.boss_hit_points), (77, 6, 13));
        assert!(scripted_turn(&mut gs, 8, None));
        // Boss turn 1: poison deals 3 (timer 5), then 8 damage.
        assert_eq!((gs.player_hit_points, gs.player_mana, gs.boss_hit_points, gs.poison), (2, 77, 10, 5));
        assert!(scripted_turn(&mut gs, 8, Some(Spell::Missile)));
        // Player turn 2: poison deals 3 (timer 4), then the missile.
        assert_eq!((gs.player_hit_points, gs.player_mana, gs.boss_hit_points, gs.poison), (2, 24, 3, 4));
        assert!(!scripted_turn(&mut gs, 8, None));
        // Boss turn 2: the poison kill comes before any blow lands.
        assert!(gs.boss_hit_points <= 0);
        assert!(gs.player_hit_points > 0);
        assert_eq!(gs.spent, 226);
    }

    #[test]
    fn statement_example_two_beats_the_14_hp_boss() {
        let gs = replay(
            &[Spell::Recharge, Spell::Shield, Spell::Drain, Spell::Poison, Spell::Missile],
            10,
            250,
            14,
            8,
        );
        assert!(gs.player_hit_points > 0);
        assert_eq!(gs.player_hit_points, 1);
        assert_eq!(gs.spent, 229 + 113 + 73 + 173 + 53);
        assert_eq!(gs.player_mana, 114);
    }

    #[test]
    fn statement_example_two_walkthrough_step_by_step() {
        let mut gs = GameState::fresh(10, 250, 14, true);
        assert!(scripted_turn(&mut gs, 8, Some(Spell::Recharge)));
        // Player turn 1: recharge starts (timer 5), 250 - 229 = 21.
        assert_eq!((gs.player_mana, gs.recharge, gs.boss_hit_points), (21, 5, 14));
        assert!(scripted_turn(&mut gs, 8, None));
        // Boss turn 1: +101 (timer 4), then 8 damage.
        assert_eq!((gs.player_hit_points, gs.player_mana, gs.recharge), (2, 122, 4));
        assert!(scripted_turn(&mut gs, 8, Some(Spell::Shield)));
        // Player turn 2: +101 (timer 3), then 223 - 113 = 110, shield timer 6.
        assert_eq!((gs.player_mana, gs.shield, gs.recharge), (110, 6, 3));
        assert!(scripted_turn(&mut gs, 8, None));
        // Boss turn 2: +101 = 211 (timer 2), shield timer 5, 8 - 7 = 1 damage.
        assert_eq!((gs.player_hit_points, gs.player_mana, gs.shield, gs.recharge), (1, 211, 5, 2));
        assert!(scripted_turn(&mut gs, 8, Some(Spell::Drain)));
        // Player turn 3: +101 = 312 (timer 1), shield 4; drain: boss 14 -> 12, heal to 3.
        assert_eq!((gs.player_hit_points, gs.player_mana, gs.boss_hit_points, gs.shield), (3, 239, 12, 4));
        assert!(scripted_turn(&mut gs, 8, None));
        // Boss turn 3: +101 = 340, recharge wears off, shield 3, 1 damage.
        assert_eq!((gs.player_hit_points, gs.player_mana, gs.shield, gs.recharge), (2, 340, 3, 0));
        assert!(scripted_turn(&mut gs, 8, Some(Spell::Poison)));
        // Player turn 4: shield 2, poison starts (timer 6), 340 - 173 = 167.
        assert_eq!((gs.player_mana, gs.poison, gs.shield), (167, 6, 2));
        assert!(scripted_turn(&mut gs, 8, None));
        // Boss turn 4: shield 1, poison boss 12 -> 9 (timer 5), 1 damage.
        assert_eq!((gs.player_hit_points, gs.boss_hit_points, gs.shield, gs.poison), (1, 9, 1, 5));
        assert!(scripted_turn(&mut gs, 8, Some(Spell::Missile)));
        // Player turn 5: shield wears off, poison boss 9 -> 6 (timer 4), missile 6 -> 2.
        assert_eq!(
            (gs.player_hit_points, gs.player_mana, gs.boss_hit_points, gs.shield, gs.poison),
            (1, 114, 2, 0, 4)
        );
        assert!(!scripted_turn(&mut gs, 8, None));
        // Boss turn 5: poison finishes him before the blow lands.
        assert!(gs.boss_hit_points <= 0);
        assert!(gs.player_hit_points > 0);
        assert_eq!(gs.spent, 641);
    }

    #[test]
    fn lowest_legal_answer_wins_on_the_statement_boss() {
        // Player-first fight against the second example's 14-hp / 8-damage
        // boss: the exhaustive search must agree with itself trivially, but
        // also must find something no better than the hand-played 641-mana
        // script above (which only proves feasibility, not optimality).
        let answer = least_mana_to_win(14, 8, true);
        assert!(answer <= 641);
        assert!(answer > 0);
    }

    #[test]
    fn shield_floor_never_zeroes_boss_damage() {
        let mut gs = GameState::fresh(10, 500, 100, true);
        gs.shield = SHIELD_TURNS;
        assert_eq!(boss_attack_damage(&gs, 1), 1);
        assert_eq!(boss_attack_damage(&gs, 9), 2);
        let bare = GameState::fresh(10, 500, 100, true);
        assert_eq!(boss_attack_damage(&bare, 1), 1);
    }

    #[test]
    fn unaffordable_and_still_active_spells_are_rejected() {
        let mut gs = GameState::fresh(10, 50, 10, true);
        for spell in SPELLS {
            assert!(!try_cast(&mut gs, spell), "{spell:?} should be unaffordable on 50 mana");
        }
        assert_eq!(gs.player_mana, 50);
        let mut busy = GameState::fresh(10, 500, 10, true);
        busy.poison = POISON_TURNS;
        busy.shield = SHIELD_TURNS;
        busy.recharge = RECHARGE_TURNS;
        assert!(!try_cast(&mut busy, Spell::Poison));
        assert!(!try_cast(&mut busy, Spell::Shield));
        assert!(!try_cast(&mut busy, Spell::Recharge));
        assert!(try_cast(&mut busy, Spell::Missile));
        assert_eq!(busy.player_mana, 500 - 53);
    }
}