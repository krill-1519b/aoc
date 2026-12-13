use std::fs;

/// One moon: 3-D position and velocity. Gravity couples moons pairwise but
/// each axis evolves independently (velocity change on an axis depends only
/// on positions on that axis).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Moon {
    pos: [i64; 3],
    vel: [i64; 3],
}

fn parse_input(text: &str) -> Vec<Moon> {
    text.lines()
        .filter(|l| l.starts_with('<'))
        .map(|l| {
            let mut nums = l
                .trim_start_matches('<')
                .trim_end_matches('>')
                .split([',', '=', ' ', '<', '>'])
                .filter_map(|t| t.trim().parse::<i64>().ok());
            Moon {
                pos: [nums.next().unwrap(), nums.next().unwrap(), nums.next().unwrap()],
                vel: [0, 0, 0],
            }
        })
        .collect()
}

/// One time step: apply gravity for every pair on every axis (order within
/// the step matters — velocities update before any position moves), then
/// move every moon by its velocity.
fn step(moons: &mut [Moon]) {
    for i in 0..moons.len() {
        for j in (i + 1)..moons.len() {
            for ax in 0..3 {
                match moons[i].pos[ax].cmp(&moons[j].pos[ax]) {
                    std::cmp::Ordering::Less => {
                        moons[i].vel[ax] += 1;
                        moons[j].vel[ax] -= 1;
                    }
                    std::cmp::Ordering::Greater => {
                        moons[i].vel[ax] -= 1;
                        moons[j].vel[ax] += 1;
                    }
                    std::cmp::Ordering::Equal => {}
                }
            }
        }
    }
    for m in moons.iter_mut() {
        for ax in 0..3 {
            m.pos[ax] += m.vel[ax];
        }
    }
}

fn energy(moons: &[Moon]) -> i64 {
    moons
        .iter()
        .map(|m| {
            let pot: i64 = m.pos.iter().map(|v| v.abs()).sum();
            let kin: i64 = m.vel.iter().map(|v| v.abs()).sum();
            pot * kin
        })
        .sum()
}

fn simulate(moons: &mut [Moon], steps: usize) -> i64 {
    for _ in 0..steps {
        step(moons);
    }
    energy(moons)
}

/// Number of steps until every moon has both position AND velocity back at
/// its initial value. Gravity never couples axes, so each axis' state tuple
/// (all positions + velocities on it) evolves independently and recurrs; the
/// whole system repeats at the lcm of the three axis periods.
fn steps_to_initial(moons: &[Moon]) -> u64 {
    let (px, py, pz) = (axis_period(moons, 0), axis_period(moons, 1), axis_period(moons, 2));
    lcm(lcm(px, py), pz)
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn lcm(a: u64, b: u64) -> u64 {
    a / gcd(a, b) * b
}

/// Period of one axis: simulate until its state tuple recurs. Panics if the
/// recurrence has a transient tail (initial state not hit again at a multiple
/// of the period), which would invalidate the lcm argument.
fn axis_period(moons: &[Moon], ax: usize) -> u64 {
    use std::collections::HashMap;
    let snap = |cs: &[Moon]| -> [i64; 8] {
        let mut s = [0i64; 8];
        for (i, m) in cs.iter().enumerate() {
            s[i] = m.pos[ax];
            s[4 + i] = m.vel[ax];
        }
        s
    };
    let mut seen: HashMap<[i64; 8], u64> = HashMap::new();
    let mut cur: Vec<Moon> = moons.to_vec();
    seen.insert(snap(&cur), 0);
    let mut n = 0u64;
    loop {
        step(&mut cur);
        n += 1;
        let s = snap(&cur);
        match seen.get(&s) {
            Some(&first) => {
                assert_eq!(first, 0, "axis {ax} has a transient tail");
                return n;
            }
            None => {
                seen.insert(s, n);
            }
        }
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
    let moons = parse_input(&load_input());
    println!("Part A (total energy after 1000 steps): {}", simulate(&mut moons.clone(), 1000));
    println!("Part B (steps until system repeats): {}", steps_to_initial(&moons));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX1: &str = "<x=-1, y=0, z=2>\n<x=2, y=-10, z=-7>\n<x=4, y=-8, z=8>\n<x=3, y=5, z=-1>";
    const EX2: &str = "<x=-8, y=-10, z=0>\n<x=5, y=5, z=10>\n<x=2, y=-7, z=3>\n<x=9, y=-8, z=-3>";

    #[test]
    fn example_one_after_one_step() {
        // Statement's first printed step for EX1.
        let mut moons = parse_input(EX1);
        step(&mut moons);
        assert_eq!(
            moons,
            vec![
                Moon { pos: [2, -1, 1], vel: [3, -1, -1] },
                Moon { pos: [3, -7, -4], vel: [1, 3, 3] },
                Moon { pos: [1, -7, 5], vel: [-3, 1, -3] },
                Moon { pos: [2, 2, 0], vel: [-1, -3, 1] },
            ]
        );
    }

    #[test]
    fn example_one_energy_after_ten_steps() {
        assert_eq!(simulate(&mut parse_input(EX1), 10), 179);
    }

    #[test]
    fn example_two_energy_after_hundred_steps() {
        assert_eq!(simulate(&mut parse_input(EX2), 100), 1940);
    }

    #[test]
    fn part_two_statement_anchors() {
        // Live Part Two statement: EX1 repeats after 2772 steps, EX2 after
        // 4686774924 — both matches are back at the INITIAL state.
        assert_eq!(steps_to_initial(&parse_input(EX1)), 2772);
        assert_eq!(steps_to_initial(&parse_input(EX2)), 4686774924);
    }

    #[test]
    fn two_moon_oscillation_returns_home() {
        // Two moons pulled together on x only must return exactly to start:
        // they oscillate symmetrically about the midpoint.
        let mut moons = vec![
            Moon { pos: [0, 0, 0], vel: [0, 0, 0] },
            Moon { pos: [2, 0, 0], vel: [0, 0, 0] },
        ];
        // Step through until repeat; with 2 moons the dynamics are symmetric
        // so the state must recur (and the scan finds the true period).
        let n = steps_to_initial(&moons);
        assert!(n > 0 && n < 1000, "period should be small, got {n}");
        for _ in 0..n {
            step(&mut moons);
        }
        assert_eq!(moons, vec![
            Moon { pos: [0, 0, 0], vel: [0, 0, 0] },
            Moon { pos: [2, 0, 0], vel: [0, 0, 0] },
        ]);
    }
}