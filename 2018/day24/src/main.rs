use std::env;
use std::fs;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    Immune,
    Infection,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Atk {
    Fire,
    Cold,
    Slashing,
    Radiation,
    Bludgeoning,
}

impl Atk {
    fn name(self) -> &'static str {
        match self {
            Atk::Fire => "fire",
            Atk::Cold => "cold",
            Atk::Slashing => "slashing",
            Atk::Radiation => "radiation",
            Atk::Bludgeoning => "bludgeoning",
        }
    }
}

#[derive(Clone)]
struct Group {
    side: Side,
    units: i64,
    hp: i64,
    initiative: i64,
    damage: i64,
    attack: Atk,
    weak: Vec<String>,
    immune: Vec<String>,
}

impl Group {
    fn power(&self) -> i64 {
        self.units * self.damage
    }

    /// Damage this group would deal to `def` (0 if immune, doubled if weak).
    fn dmg_to(&self, def: &Group) -> i64 {
        if def.immune.iter().any(|t| t == self.attack.name()) {
            0
        } else if def.weak.iter().any(|t| t == self.attack.name()) {
            2 * self.power()
        } else {
            self.power()
        }
    }

    /// Units lost by `def` taking `dmg` (whole units only, most possible killed).
    fn apply(d: &mut Group, dmg: i64) {
        d.units -= (dmg / d.hp).min(d.units);
    }
}

/// Parses the army blocks of the statement/input format.
fn parse(input: &str) -> Vec<Group> {
    let mut groups = Vec::new();
    let mut side = None;
    for raw in input.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        match line {
            "Immune System:" => {
                side = Some(Side::Immune);
                continue;
            }
            "Infection:" => {
                side = Some(Side::Infection);
                continue;
            }
            _ => {}
        }
        let side = side.expect("group before army header");
        // "<n> units each with <hp> hit points[(...)] with an attack that does
        // <d> <type> damage at initiative <i>"
        let cut = line
            .find(" units each with ")
            .unwrap_or_else(|| panic!("bad group line {:?}", line));
        let (units_s, rest) = (&line[..cut], &line[cut + " units each with ".len()..]);
        let hp_end = rest
            .find(" hit points")
            .unwrap_or_else(|| panic!("bad hp line {:?}", line));
        let hp_s = &rest[..hp_end];
        let mut tail = &rest[hp_end + " hit points".len()..];
        // Optional "(weak to ...; immune to ...)" right after "hit points".
        let mut traits = None;
        if let Some(r) = tail.strip_prefix(" (") {
            let end = r.find(')').unwrap_or_else(|| panic!("unterminated traits {:?}", r));
            traits = Some(&r[..end]);
            tail = &r[end + 1..];
        }
        assert!(
            tail.starts_with(" with an attack that does "),
            "{:?} in {:?}",
            tail,
            line
        );
        let atk = &tail[" with an attack that does ".len()..];
        let (dmg_s, atk_rest) = atk.split_once(' ').expect("damage value");
        let mark = " damage at initiative ";
        let pos = atk_rest
            .find(mark)
            .unwrap_or_else(|| panic!("bad attack line {:?}", atk));
        let atype = &atk_rest[..pos];
        let init_s = &atk_rest[pos + mark.len()..];
        let mut weak = Vec::new();
        let mut immune = Vec::new();
        if let Some(t) = traits {
            for clause in t.split(';') {
                let clause = clause.trim();
                let (kind, list) = if let Some(r) = clause.strip_prefix("weak to ") {
                    (&mut weak, r)
                } else if let Some(r) = clause.strip_prefix("immune to ") {
                    (&mut immune, r)
                } else {
                    panic!("bad trait clause {:?}", clause);
                };
                for name in list.split(", ") {
                    kind.push(name.to_string());
                }
            }
        }
        groups.push(Group {
            side,
            units: units_s.trim().parse().expect("units"),
            hp: hp_s.trim().parse().expect("hp"),
            initiative: init_s.trim().parse().expect("initiative"),
            damage: dmg_s.trim().parse().expect("damage"),
            attack: match atype {
                "fire" => Atk::Fire,
                "cold" => Atk::Cold,
                "slashing" => Atk::Slashing,
                "radiation" => Atk::Radiation,
                "bludgeoning" => Atk::Bludgeoning,
                other => panic!("unknown attack type {:?}", other),
            },
            weak,
            immune,
        });
    }
    groups
}

/// One combat round: target selection then attacks in decreasing initiative.
/// Returns true while both armies still have units.
fn fight_round(groups: &mut [Group]) -> bool {
    let mut targets: Vec<Option<usize>> = vec![None; groups.len()];
    let mut targeted = vec![false; groups.len()];
    // Selection order: power desc, initiative desc; stable on index.
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by(|&a, &b| {
        groups[b]
            .power()
            .cmp(&groups[a].power())
            .then_with(|| groups[b].initiative.cmp(&groups[a].initiative))
            .then_with(|| a.cmp(&b))
    });
    for &ai in &order {
        if groups[ai].units <= 0 {
            continue;
        }
        let mut best: Option<(usize, i64, i64, i64)> = None; // (idx, dmg, power, init)
        for (di, g) in groups.iter().enumerate() {
            if targeted[di] || g.side == groups[ai].side || g.units <= 0 {
                continue;
            }
            let dmg = groups[ai].dmg_to(g);
            if dmg == 0 {
                continue; // cannot deal damage to anyone -> no target
            }
            let cand = (di, dmg, g.power(), g.initiative);
            let better = match best {
                None => true,
                Some((_, bd, bp, bi)) => {
                    dmg > bd || (dmg == bd && (g.power() > bp || (g.power() == bp && g.initiative > bi)))
                }
            };
            if better {
                best = Some(cand);
            }
        }
        if let Some((di, _, _, _)) = best {
            targets[ai] = Some(di);
            targeted[di] = true;
        }
    }
    // Attack order: initiative desc across both armies (indices break ties;
    // every initiative in the real input is distinct).
    let mut aorder: Vec<usize> = (0..groups.len()).collect();
    aorder.sort_by(|&a, &b| {
        groups[b]
            .initiative
            .cmp(&groups[a].initiative)
            .then_with(|| a.cmp(&b))
    });
    for &ai in &aorder {
        if let Some(di) = targets[ai] {
            if groups[ai].units > 0 && groups[di].units > 0 {
                let dmg = groups[ai].dmg_to(&groups[di]);
                Group::apply(&mut groups[di], dmg);
            }
        }
    }
    groups.iter().any(|g| g.side == Side::Immune && g.units > 0)
        && groups.iter().any(|g| g.side == Side::Infection && g.units > 0)
}

/// Simulates to completion; returns (immune units, infection units), or None
/// if combat stalls (neither side can ever kill another unit).
fn outcome(mut groups: Vec<Group>) -> Option<(i64, i64)> {
    let mut rounds = 0;
    while fight_round(&mut groups) {
        rounds += 1;
        if rounds > 1_000_000 {
            return None;
        }
    }
    let imm: i64 = groups
        .iter()
        .filter(|g| g.side == Side::Immune)
        .map(|g| g.units)
        .sum();
    let inf: i64 = groups
        .iter()
        .filter(|g| g.side == Side::Infection)
        .map(|g| g.units)
        .sum();
    Some((imm, inf))
}

fn simulate(groups: Vec<Group>) -> i64 {
    let (imm, inf) = outcome(groups).expect("combat converges");
    imm.max(inf)
}

/// A boost adds `boost` to the attack damage of every immune group.
fn with_boost(groups: &[Group], boost: i64) -> Vec<Group> {
    let mut boosted = groups.to_vec();
    for g in boosted.iter_mut() {
        if g.side == Side::Immune {
            g.damage += boost;
        }
    }
    boosted
}

/// Smallest non-negative boost that lets the immune system win, paired with
/// the immune units it has left afterwards.
fn smallest_winning_boost(groups: &[Group]) -> Option<(i64, i64)> {
    let mut boost = 0i64;
    loop {
        if boost > 2_000_000 {
            return None;
        }
        if let Some((imm, inf)) = outcome(with_boost(groups, boost)) {
            if imm > 0 && inf == 0 {
                return Some((boost, imm));
            }
        }
        boost += 1;
    }
}

fn load_input() -> String {
    let candidates = [
        "input.txt".to_string(),
        format!("{}/input.txt", env!("CARGO_MANIFEST_DIR")),
    ];
    for path in &candidates {
        if let Ok(s) = fs::read_to_string(path) {
            return s;
        }
    }
    eprintln!("error: no input.txt found (looked in cwd and manifest dir)");
    std::process::exit(1);
}

fn main() {
    let input = load_input();
    let groups = parse(&input);
    println!("Part A (winning army units): {}", simulate(groups.clone()));
    let (boost, left) = smallest_winning_boost(&groups).expect("a winning boost exists");
    println!("Part B (smallest boost {}): {}", boost, left);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Immune System:
17 units each with 5390 hit points (weak to radiation, bludgeoning) with an attack that does 4507 fire damage at initiative 2
989 units each with 1274 hit points (immune to fire; weak to bludgeoning, slashing) with an attack that does 25 slashing damage at initiative 3

Infection:
801 units each with 4706 hit points (weak to radiation) with an attack that does 116 bludgeoning damage at initiative 1
4485 units each with 2961 hit points (immune to radiation; weak to fire, cold) with an attack that does 12 slashing damage at initiative 4";

    #[test]
    fn example_parse() {
        let groups = parse(EXAMPLE);
        assert_eq!(groups.len(), 4);
        assert_eq!(groups[0].power(), 17 * 4507);
        assert_eq!(groups[3].attack, Atk::Slashing);
        assert_eq!(groups[3].immune, vec!["radiation".to_string()]);
        assert_eq!(groups[3].weak, vec!["fire".to_string(), "cold".to_string()]);
    }

    /// The statement prints the state after the first fight; pinning it
    /// validates selection tie-breaks, weakness/immunity multipliers, and the
    /// initiative-ordered attack phase (including mid-phase unit changes).
    #[test]
    fn example_first_fight_state() {
        let mut groups = parse(EXAMPLE);
        assert!(fight_round(&mut groups));
        let imm: Vec<i64> = groups
            .iter()
            .filter(|g| g.side == Side::Immune && g.units > 0)
            .map(|g| g.units)
            .collect();
        let inf: Vec<i64> = groups
            .iter()
            .filter(|g| g.side == Side::Infection && g.units > 0)
            .map(|g| g.units)
            .collect();
        assert_eq!(imm, vec![905]);
        assert_eq!(inf, vec![797, 4434]);
    }

    #[test]
    fn example_part_one() {
        assert_eq!(simulate(parse(EXAMPLE)), 5216);
    }

    /// Statement: boosting the example by 1570 lets the immune system win
    /// with 51 units left.
    #[test]
    fn example_boost_1570_wins() {
        let (imm, inf) = outcome(with_boost(&parse(EXAMPLE), 1570)).expect("converges");
        assert_eq!((imm, inf), (51, 0));
    }
}