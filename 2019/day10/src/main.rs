use std::collections::HashSet;
use std::cmp::Ordering;
use std::fs;

/// Asteroid positions (x = column, y = row) from a `.`/`#` map.
fn parse_map(map: &str) -> Vec<(i64, i64)> {
    map.trim_end()
        .lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars().enumerate().filter(move |&(_, c)| c == '#').map(move |(x, _)| (x as i64, y as i64))
        })
        .collect()
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// How many other asteroids `at` can detect: one per distinct line-of-sight
/// direction (the nearest asteroid along each ray blocks the rest).
fn detected(map_asteroids: &[(i64, i64)], at: (i64, i64)) -> usize {
    let mut dirs = HashSet::new();
    for &(x, y) in map_asteroids {
        if (x, y) == at {
            continue;
        }
        let (dx, dy) = (x - at.0, y - at.1);
        let g = gcd(dx.abs(), dy.abs());
        dirs.insert((dx / g, dy / g));
    }
    dirs.len()
}

fn best_station(map: &str) -> ((i64, i64), usize) {
    let asteroids = parse_map(map);
    let mut best = ((0, 0), 0usize);
    for &a in &asteroids {
        let n = detected(&asteroids, a);
        if n > best.1 {
            best = (a, n);
        }
    }
    best
}

/// Half-plane sector of a direction vector under clockwise-from-north
/// ordering (screen coords: y grows downward). Sectors run N->E, E->S,
/// S->W, W->N, each [k*90°, (k+1)*90°).
fn cw_sector(dx: i64, dy: i64) -> u8 {
    if dy < 0 && dx >= 0 {
        0
    } else if dx > 0 && dy >= 0 {
        1
    } else if dy > 0 && dx <= 0 {
        2
    } else {
        3
    }
}

/// Order two directions clockwise starting from north; exact integer math.
fn ray_order(a: (i64, i64), b: (i64, i64)) -> Ordering {
    cw_sector(a.0, a.1)
        .cmp(&cw_sector(b.0, b.1))
        .then_with(|| {
            // Within a sector, earlier-in-sweep means cross(a, b) > 0.
            let cross = a.0 * b.1 - a.1 * b.0;
            if cross > 0 { Ordering::Less } else if cross < 0 { Ordering::Greater } else { Ordering::Equal }
        })
}

/// Vaporization order: the laser sweeps clockwise from north, vaporizing the
/// nearest remaining asteroid on each ray per pass; newly exposed asteroids
/// behind one wait for the next full rotation. The station is the laser
/// platform and is never vaporized.
fn vaporize(map: &str, station: (i64, i64)) -> Vec<(i64, i64)> {
    let mut rays: Vec<((i64, i64), Vec<(i64, (i64, i64))>)> = Vec::new();
    for &(x, y) in &parse_map(map) {
        if (x, y) == station {
            continue;
        }
        let (dx, dy) = (x - station.0, y - station.1);
        let g = gcd(dx.abs(), dy.abs());
        let dir = (dx / g, dy / g);
        let dist2 = dx * dx + dy * dy;
        match rays.iter_mut().find(|(d, _)| *d == dir) {
            Some((_, list)) => list.push((dist2, (x, y))),
            None => rays.push((dir, vec![(dist2, (x, y))])),
        }
    }
    for (_, list) in rays.iter_mut() {
        list.sort_unstable();
    }
    rays.sort_by(|a, b| ray_order(a.0, b.0));
    let mut order = Vec::new();
    loop {
        let mut fired = false;
        for (_, list) in rays.iter_mut() {
            if let Some((_, pos)) = list.first().cloned() {
                list.remove(0);
                order.push(pos);
                fired = true;
            }
        }
        if !fired {
            break;
        }
    }
    order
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
    let map = load_input();
    let (station, n) = best_station(&map);
    println!("Part A (best station {},{}): {n} asteroids detected", station.0, station.1);
    let order = vaporize(&map, station);
    let total = parse_map(&map).len() - 1;
    assert_eq!(order.len(), total, "laser must vaporize every non-station asteroid");
    let &(x, y) = order.get(199).expect("at least 200 asteroids");
    println!("Part B (200th vaporized at {x},{y}): {}", x * 100 + y);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX1: &str = ".#..#\n.....\n#####\n....#\n...##";
    const EX2: &str = "......#.#.\n#..#.#....\n..#######.\n.#.#.###..\n.#..#.....\n..#....#.#\n#..#....#.\n.##.#..###\n##...#..#.\n.#....####";
    const EX3: &str = "#.#...#.#.\n.###....#.\n.#....#...\n##.#.#.#.#\n....#.#.#.\n.##..###.#\n..#...##..\n..##....##\n......#...\n.####.###.";
    const EX4: &str = ".#..#..###\n####.###.#\n....###.#.\n..###.##.#\n##.##.#.#.\n....###..#\n..#.#..#.#\n#..#.#.###\n.##...##.#\n.....#.#..";
    const EX5: &str = ".#..##.###...#######\n##.############..##.\n.#.######.########.#\n.###.#######.####.#.\n#####.##.#.##.###.##\n..#####..#.#########\n####################\n#.####....###.#.#.##\n##.#################\n#####.##.###..####..\n..######..##.#######\n####.##.####...##..#\n.#####..#.######.###\n##...#.##########...\n#.##########.#######\n.####.#.###.###.#.##\n....##.##.###..#####\n.#.#.###########.###\n#.#.#.#####.####.###\n###.##.####.##.#..##";

    #[test]
    fn example_maps() {
        assert_eq!(best_station(EX1), ((3, 4), 8));
        assert_eq!(best_station(EX2), ((5, 8), 33));
        assert_eq!(best_station(EX3), ((1, 2), 35));
        assert_eq!(best_station(EX4), ((6, 3), 41));
        assert_eq!(best_station(EX5), ((11, 13), 210));
    }

    #[test]
    fn example_one_detection_grid() {
        // Statement prints per-location counts for EX1:
        //   .7..7 / ..... / 67775 / ....7 / ...87
        let expected = [
            [0, 7, 0, 0, 7],
            [0, 0, 0, 0, 0],
            [6, 7, 7, 7, 5],
            [0, 0, 0, 0, 7],
            [0, 0, 0, 8, 7],
        ];
        let asteroids = parse_map(EX1);
        for y in 0..5 {
            for x in 0..5 {
                if EX1.lines().nth(y).unwrap().as_bytes()[x] == b'#' {
                    assert_eq!(detected(&asteroids, (x as i64, y as i64)), expected[y][x], "cell {x},{y}");
                }
            }
        }
    }

    #[test]
    fn collinear_blocking() {
        // A middle asteroid blocks only its exact-direction neighbor.
        assert_eq!(detected(&[(0, 0)], (0, 0)), 0);
        assert_eq!(detected(&[(0, 0), (2, 0)], (0, 0)), 1);
        assert_eq!(detected(&[(0, 0), (1, 0), (2, 0)], (0, 0)), 1);
        assert_eq!(detected(&[(0, 0), (1, 0), (0, 1), (2, 2)], (0, 0)), 3);
    }

    #[test]
    fn part_two_statement_anchors() {
        // Every anchor printed by the live Part Two statement for EX5 with
        // station 11,13 (299 vaporizable; the station is the laser platform).
        let order = vaporize(EX5, (11, 13));
        assert_eq!(order.len(), 299);
        let at = |n: usize| order[n - 1];
        assert_eq!(at(1), (11, 12));
        assert_eq!(at(2), (12, 1));
        assert_eq!(at(3), (12, 2));
        assert_eq!(at(10), (12, 8));
        assert_eq!(at(20), (16, 0));
        assert_eq!(at(50), (16, 9));
        assert_eq!(at(100), (10, 16));
        assert_eq!(at(199), (9, 6));
        assert_eq!(at(200), (8, 2));
        assert_eq!(at(201), (10, 9));
        assert_eq!(at(299), (11, 1));
    }
}