use std::env;
use std::fs;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Elf,
    Goblin,
}

#[derive(Clone, Debug)]
struct Unit {
    side: Side,
    row: usize,
    col: usize,
    hp: i32,
}

const ATTACK: i32 = 3;
const START_HP: i32 = 200;
/// Neighbor offsets in reading order: up, left, right, down.
const DIRS: [(isize, isize); 4] = [(-1, 0), (0, -1), (0, 1), (1, 0)];

/// Parses the map into a wall grid (rows padded to equal width with walls)
/// and the initial units.
fn parse(input: &str) -> (Vec<Vec<bool>>, Vec<Unit>) {
    let lines: Vec<&str> = input.lines().collect();
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let mut walls = Vec::new();
    let mut units = Vec::new();
    for (r, line) in lines.iter().enumerate() {
        let mut wrow = Vec::with_capacity(width);
        for (c, ch) in line.chars().enumerate() {
            match ch {
                '#' => wrow.push(true),
                'G' => {
                    wrow.push(false);
                    units.push(Unit { side: Side::Goblin, row: r, col: c, hp: START_HP });
                }
                'E' => {
                    wrow.push(false);
                    units.push(Unit { side: Side::Elf, row: r, col: c, hp: START_HP });
                }
                '.' => wrow.push(false),
                _ => {}
            }
        }
        while wrow.len() < width {
            wrow.push(true);
        }
        walls.push(wrow);
    }
    (walls, units)
}

/// Attacks if any listed target is orthogonally adjacent: fewest HP wins,
/// ties broken by reading order. Returns whether an attack happened.
fn try_attack(units: &mut [Unit], ui: usize, targets: &[usize], atk: i32) -> bool {
    let u = &units[ui];
    let mut victim: Option<usize> = None;
    for &j in targets {
        if units[j].hp <= 0 {
            continue;
        }
        let dr = units[j].row as isize - u.row as isize;
        let dc = units[j].col as isize - u.col as isize;
        if dr.abs() + dc.abs() != 1 {
            continue;
        }
        let better = match victim {
            None => true,
            Some(v) => {
                (units[j].hp, units[j].row, units[j].col) < (units[v].hp, units[v].row, units[v].col)
            }
        };
        if better {
            victim = Some(j);
        }
    }
    match victim {
        None => false,
        Some(v) => {
            units[v].hp -= atk;
            true
        }
    }
}

/// Moves one step toward the nearest reachable square that is in range of a
/// target (fewest steps, reading-order tie-break); the step itself is the
/// first in reading order among equally good ones. Does nothing if no
/// target square is reachable or none exist.
fn move_toward(walls: &[Vec<bool>], units: &mut [Unit], ui: usize, targets: &[usize]) {
    let height = walls.len();
    let width = walls[0].len();
    let mut occ = vec![false; height * width];
    for u in units.iter() {
        if u.hp > 0 {
            occ[u.row * width + u.col] = true;
        }
    }
    let start = units[ui].row * width + units[ui].col;
    let mut dist = vec![-1i32; height * width];
    let mut queue = vec![start];
    dist[start] = 0;
    let mut head = 0;
    while head < queue.len() {
        let cur = queue[head];
        head += 1;
        let cr = cur / width;
        let cc = cur % width;
        for (dr, dc) in DIRS {
            let nr = cr as isize + dr;
            let nc = cc as isize + dc;
            if nr < 0 || nc < 0 || nr >= height as isize || nc >= width as isize {
                continue;
            }
            let ni = nr as usize * width + nc as usize;
            if walls[nr as usize][nc as usize] || occ[ni] || dist[ni] >= 0 {
                continue;
            }
            dist[ni] = dist[cur] + 1;
            queue.push(ni);
        }
    }
    // Nearest reachable square adjacent to any living target.
    let mut best: Option<(i32, usize, usize)> = None;
    for &j in targets {
        if units[j].hp <= 0 {
            continue;
        }
        for (dr, dc) in DIRS {
            let nr = units[j].row as isize + dr;
            let nc = units[j].col as isize + dc;
            if nr < 0 || nc < 0 || nr >= height as isize || nc >= width as isize {
                continue;
            }
            let ni = nr as usize * width + nc as usize;
            if walls[nr as usize][nc as usize] || occ[ni] || dist[ni] < 0 {
                continue;
            }
            let key = (dist[ni], nr as usize, nc as usize);
            if best.map_or(true, |b| key < b) {
                best = Some(key);
            }
        }
    }
    let (best_dist, tr, tc) = match best {
        None => return,
        Some(b) => b,
    };
    // Distances back to the chosen target square; a valid step is a free
    // neighbor exactly one step closer to it (first in reading order).
    let goal = tr * width + tc;
    let mut dgoal = vec![-1i32; height * width];
    let mut gqueue = vec![goal];
    dgoal[goal] = 0;
    let mut ghead = 0;
    while ghead < gqueue.len() {
        let cur = gqueue[ghead];
        ghead += 1;
        let cr = cur / width;
        let cc = cur % width;
        for (dr, dc) in DIRS {
            let nr = cr as isize + dr;
            let nc = cc as isize + dc;
            if nr < 0 || nc < 0 || nr >= height as isize || nc >= width as isize {
                continue;
            }
            let ni = nr as usize * width + nc as usize;
            if walls[nr as usize][nc as usize] || occ[ni] || dgoal[ni] >= 0 {
                continue;
            }
            dgoal[ni] = dgoal[cur] + 1;
            gqueue.push(ni);
        }
    }
    let ur = units[ui].row;
    let uc = units[ui].col;
    for (dr, dc) in DIRS {
        let nr = ur as isize + dr;
        let nc = uc as isize + dc;
        if nr < 0 || nc < 0 || nr >= height as isize || nc >= width as isize {
            continue;
        }
        let ni = nr as usize * width + nc as usize;
        if walls[nr as usize][nc as usize] || occ[ni] {
            continue;
        }
        if dgoal[ni] == best_dist - 1 {
            units[ui].row = nr as usize;
            units[ui].col = nc as usize;
            return;
        }
    }
    unreachable!("chosen square was reachable, so a shortest-path step exists");
}

/// Result of a finished battle: rounds completed, summed HP of all
/// survivors, summed HP of surviving elves, elves lost, and goblins still
/// standing.
struct Outcome {
    rounds: usize,
    survivor_hp: i32,
    elf_hp: i32,
    elf_deaths: usize,
    goblins_alive: usize,
}

/// Runs the battle until a unit begins its turn with no targets. Goblins
/// always attack with 3; elves with `elf_attack`.
fn battle(walls: &[Vec<bool>], mut units: Vec<Unit>, elf_attack: i32) -> Outcome {
    const MAX_ROUNDS: u64 = 1_000_000;
    let mut rounds = 0usize;
    loop {
        assert!(rounds < MAX_ROUNDS as usize, "combat never ended");
        // Turn order: reading order of positions at the start of the round.
        let mut order: Vec<usize> = (0..units.len()).filter(|&i| units[i].hp > 0).collect();
        order.sort_by_key(|&i| (units[i].row, units[i].col));
        let mut combat_over = false;
        for &ui in &order {
            if units[ui].hp <= 0 {
                continue; // died earlier this round
            }
            let targets: Vec<usize> = (0..units.len())
                .filter(|&j| units[j].hp > 0 && units[j].side != units[ui].side)
                .collect();
            if targets.is_empty() {
                combat_over = true;
                break;
            }
            let atk = if units[ui].side == Side::Elf { elf_attack } else { ATTACK };
            if !try_attack(&mut units, ui, &targets, atk) {
                move_toward(walls, &mut units, ui, &targets);
                try_attack(&mut units, ui, &targets, atk);
            }
        }
        if combat_over {
            let mut survivor_hp = 0i32;
            let mut elf_hp = 0i32;
            let mut goblins_alive = 0usize;
            let mut elf_deaths = 0usize;
            for u in units.iter() {
                if u.hp <= 0 {
                    if u.side == Side::Elf {
                        elf_deaths += 1;
                    }
                    continue;
                }
                survivor_hp += u.hp;
                match u.side {
                    Side::Elf => elf_hp += u.hp,
                    Side::Goblin => goblins_alive += 1,
                }
            }
            return Outcome { rounds, survivor_hp, elf_hp, elf_deaths, goblins_alive };
        }
        rounds += 1;
    }
}

/// Part Two: the lowest elf attack power (at least 4) with which the elves
/// win without a single elf dying; returns (attack, rounds * remaining
/// elf HP).
fn part2(walls: &[Vec<bool>], units: &[Unit]) -> (i32, usize) {
    const MAX_ATTACK: i32 = 10_000;
    let mut attack = 4;
    loop {
        assert!(attack <= MAX_ATTACK, "no lossless elf victory found");
        let out = battle(walls, units.to_vec(), attack);
        if out.goblins_alive == 0 && out.elf_deaths == 0 {
            return (attack, out.rounds * out.elf_hp as usize);
        }
        attack += 1;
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
    let (walls, units) = parse(&input);
    let out = battle(&walls, units.clone(), ATTACK);
    println!(
        "Part A ({} full rounds x {} hp): {}",
        out.rounds,
        out.survivor_hp,
        out.rounds * (out.survivor_hp as usize)
    );
    let (attack, outcome) = part2(&walls, &units);
    println!("Part B (elf attack {}, outcome): {}", attack, outcome);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement's full sample combat: ends before round 48 finishes;
    /// 47 full rounds x 590 hp = 27730.
    const FULL_SAMPLE: &str = "#######
#.G...#
#...EG#
#.#.#G#
#..G#E#
#.....#
#######";

    /// Five summarized combats from the statement, initial boards paired
    /// with their pinned outcomes.
    const ELF_SWEEP: &str = "#######
#G..#E#
#E#E.E#
#G.##.#
#...#E#
#...E.#
#######";

    const ELF_STOMP: &str = "#######
#E..EG#
#.#G.E#
#E.##E#
#G..#.#
#..E#.#
#######";

    const GOBLIN_SWEEP: &str = "#######
#E.G#.#
#.#G..#
#G.#.G#
#G..#.#
#...E.#
#######";

    const GOBLIN_STOMP: &str = "#######
#.E...#
#.#..G#
#.###.#
#E#G#G#
#...#G#
#######";

    const BIG_GOBLIN_SHEET: &str = "#########
#G......#
#.E.#...#
#..##..G#
#...##..#
#...#...#
#.G...G.#
#.....G.#
#########";

    fn outcome(board: &str) -> usize {
        let (walls, units) = parse(board);
        let out = battle(&walls, units, ATTACK);
        out.rounds * out.survivor_hp as usize
    }

    /// Part Two helper: lowest lossless elf attack and its outcome.
    fn part2_outcome(board: &str) -> (i32, usize) {
        let (walls, units) = parse(board);
        part2(&walls, &units)
    }

    #[test]
    fn full_sample_combat() {
        assert_eq!(outcome(FULL_SAMPLE), 27730);
    }

    #[test]
    fn summarized_combats() {
        assert_eq!(outcome(ELF_SWEEP), 36334);
        assert_eq!(outcome(ELF_STOMP), 39514);
        assert_eq!(outcome(GOBLIN_SWEEP), 27755);
        assert_eq!(outcome(GOBLIN_STOMP), 28944);
        assert_eq!(outcome(BIG_GOBLIN_SHEET), 18740);
    }

    /// Part Two examples pinned by the statement (board -> lowest lossless
    /// elf attack, outcome). ELF_SWEEP has no Part Two example in the
    /// statement; the other five do.
    #[test]
    fn part2_examples() {
        assert_eq!(part2_outcome(FULL_SAMPLE), (15, 4988));
        assert_eq!(part2_outcome(ELF_STOMP), (4, 31284));
        assert_eq!(part2_outcome(GOBLIN_SWEEP), (15, 3478));
        assert_eq!(part2_outcome(GOBLIN_STOMP), (12, 6474));
        assert_eq!(part2_outcome(BIG_GOBLIN_SHEET), (34, 1140));
    }

    #[test]
    fn real_input_shape() {
        let input = load_input();
        let (walls, units) = parse(&input);
        assert!(!walls.is_empty());
        assert!(units.iter().any(|u| u.side == Side::Elf));
        assert!(units.iter().any(|u| u.side == Side::Goblin));
        for line in input.lines() {
            for ch in line.chars() {
                assert!("#.GE".contains(ch), "odd char {:?}", ch);
            }
        }
    }
}