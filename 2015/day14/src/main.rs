use std::fs;

/// Race length given by the puzzle statement, in whole seconds.
const RACE_SECONDS: u64 = 2503;

struct Reindeer {
    /// Speed in km while flying.
    speed: u64,
    /// Seconds spent flying per burst-and-rest cycle.
    fly: u64,
    /// Seconds resting after each flight burst.
    rest: u64,
}

/// Parse lines of the form
/// `<Name> can fly <S> km/s for <F> seconds, but then must rest for <R> seconds.`
fn parse_lines(input: &str) -> Result<Vec<Reindeer>, String> {
    let mut out = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() != 15
            || w[1] != "can"
            || w[2] != "fly"
            || w[4] != "km/s"
            || w[5] != "for"
            || w[7] != "seconds,"
            || w[8] != "but"
            || w[9] != "then"
            || w[10] != "must"
            || w[11] != "rest"
            || w[12] != "for"
            || w[14] != "seconds."
        {
            return Err(format!("unexpected line: {line}"));
        }
        let speed: u64 = w[3].parse().map_err(|_| format!("bad speed on line: {line}"))?;
        let fly: u64 = w[6].parse().map_err(|_| format!("bad fly time on line: {line}"))?;
        let rest: u64 = w[13].parse().map_err(|_| format!("bad rest time on line: {line}"))?;
        out.push(Reindeer {
            speed,
            fly,
            rest,
        });
    }
    if out.is_empty() {
        return Err("no reindeer parsed".into());
    }
    Ok(out)
}

/// Distance traveled after exactly `t` seconds: full flight bursts within
/// completed cycles plus whatever of the current burst fits in the leftover
/// time (the reindeer stands still while resting).
fn distance(r: &Reindeer, t: u64) -> u64 {
    let cycle = r.fly + r.rest;
    let full = t / cycle * r.fly * r.speed;
    let into_current_cycle = t % cycle;
    full + into_current_cycle.min(r.fly) * r.speed
}

/// Part One: furthest distance after exactly `race_seconds`.
fn winning_distance(input: &str, race_seconds: u64) -> u64 {
    let reindeer = parse_lines(input).expect("invalid puzzle input");
    reindeer.iter().map(|r| distance(r, race_seconds)).max().unwrap()
}

/// Part Two: one point per second to every reindeer tied at the current lead;
/// returns the highest accumulated score after exactly `race_seconds`.
fn winning_points(input: &str, race_seconds: u64) -> u64 {
    let reindeer = parse_lines(input).expect("invalid puzzle input");
    let n = reindeer.len();
    let mut dist: Vec<u64> = vec![0; n];
    let mut scores: Vec<u64> = vec![0; n];
    for _t in 1..=race_seconds {
        for (i, r) in reindeer.iter().enumerate() {
            // Flying iff inside the flight phase of its cycle right now.
            if t_in_flight(&reindeer[i], _t) {
                dist[i] += r.speed;
            }
        }
        let lead = *dist.iter().max().unwrap();
        for i in 0..n {
            if dist[i] == lead {
                scores[i] += 1;
            }
        }
    }
    *scores.iter().max().unwrap()
}

/// Whether reindeer `r` is moving during whole second `t` (1-based).
fn t_in_flight(r: &Reindeer, t: u64) -> bool {
    (t - 1) % (r.fly + r.rest) < r.fly
}

fn load_input() -> String {
    let candidates = [
        std::path::PathBuf::from("input.txt"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt"),
    ];
    for path in candidates {
        if path.is_file() {
            return fs::read_to_string(path).expect("failed to read input.txt");
        }
    }
    panic!("input.txt not found next to cwd or crate root");
}

fn main() {
    let input = load_input();
    println!(
        "Part A (furthest flown in {}s) : {}",
        RACE_SECONDS,
        winning_distance(&input, RACE_SECONDS)
    );
    println!(
        "Part B (most scoring points in {}s) : {}",
        RACE_SECONDS,
        winning_points(&input, RACE_SECONDS)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // Example straight from the live puzzle statement: after the 1000th
    // second, Comet leads at 1120 km while Dancer has covered 1056 km.
    const STATEMENT_EXAMPLE: &str = "\
Comet can fly 14 km/s for 10 seconds, but then must rest for 127 seconds.
Dancer can fly 16 km/s for 11 seconds, but then must rest for 162 seconds.";

    #[test]
    fn statement_example_distances_at_1000s() {
        let reindeer = parse_lines(STATEMENT_EXAMPLE).unwrap();
        assert_eq!(reindeer.len(), 2);
        assert_eq!(distance(&reindeer[0], 1000), 1120);
        assert_eq!(distance(&reindeer[1], 1000), 1056);
    }

    #[test]
    fn statement_example_winner_at_1000s() {
        // Hand-checked: Comet cycle = 137 s → 7 full cycles (980 km) + 10 s
        // burst (140 km) = 1120. Dancer cycle = 173 s → 5 cycles (880 km) +
        // 11 s burst (176 km) = 1056. Comet wins.
        assert_eq!(winning_distance(STATEMENT_EXAMPLE, 1000), 1120);
    }

    #[test]
    fn mid_burst_and_rest_boundaries() {
        let reindeer = parse_lines(STATEMENT_EXAMPLE).unwrap();
        let comet = &reindeer[0];
        let dancer = &reindeer[1];
        // Statement timeline: 1 s → 14/16, 10 s → 140/160, 11 s → 140/176.
        assert_eq!(distance(comet, 1), 14);
        assert_eq!(distance(dancer, 1), 16);
        assert_eq!(distance(comet, 10), 140);
        assert_eq!(distance(dancer, 10), 160);
        assert_eq!(distance(comet, 11), 140);
        assert_eq!(distance(dancer, 11), 176);
        // Second burst resumes at cycle boundaries: 137 s is Comet's last
        // rest second, 138 starts a new burst → 14 km more.
        assert_eq!(distance(comet, 138), 154);
        // 173 s is Dancer's last rest second; 174 begins the new burst.
        assert_eq!(distance(dancer, 173), 176);
        assert_eq!(distance(dancer, 174), 192);
    }

    #[test]
    fn part_two_statement_example_scores_at_1000s() {
        // Statement: "After the 1000th second, Dancer has accumulated 689
        // points, while poor Comet, our old champion, only has 312." So
        // Dancer wins under the new scoring — 689.
        assert_eq!(winning_points(STATEMENT_EXAMPLE, 1000), 689);
    }

    #[test]
    fn part_two_scoring_mirrors_distance_ties() {
        // Two identical reindeer are tied at the lead every second; each
        // earns all of them. Sanity check on the tie rule: 1 + 9 = 10 flying
        // seconds in the first cycle and none afterwards within t <= 10.
        let input = "\
A can fly 5 km/s for 10 seconds, but then must rest for 4 seconds.
B can fly 5 km/s for 10 seconds, but then must rest for 4 seconds.";
        assert_eq!(winning_points(input, 10), 10);
    }
}