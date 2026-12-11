use std::collections::HashMap;
use std::env;
use std::fs;

#[derive(Clone, Debug)]
enum Event {
    BeginShift(u32),
    FellAsleep,
    WokeUp,
}

#[derive(Clone, Debug)]
struct Record {
    ts: String, // sortable "YYYY-MM-DD HH:MM"
    event: Event,
}

/// Parse `[YYYY-MM-DD HH:MM] <text>` lines into sortable records.
fn parse_records(input: &str) -> Vec<Record> {
    let mut recs = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let open = line.find('[').expect("no [");
        let close = line.find(']').expect("no ]");
        let ts = line[open + 1..close].to_string();
        let rest = line[close + 1..].trim();
        let event = if let Some(id) = rest.strip_prefix("Guard #") {
            let id: u32 = id.split_whitespace().next().unwrap().parse().unwrap();
            Event::BeginShift(id)
        } else if rest.starts_with("falls asleep") {
            Event::FellAsleep
        } else if rest.starts_with("wakes up") {
            Event::WokeUp
        } else {
            continue;
        };
        recs.push(Record { ts, event });
    }
    recs.sort_by(|a, b| a.ts.cmp(&b.ts));
    recs
}

/// Minute portion of a "YYYY-MM-DD HH:MM" timestamp (last two chars).
fn minute_of(ts: &str) -> usize {
    ts[ts.len() - 2..].parse().unwrap()
}

/// Per-guard: total minutes asleep, and count per minute 0..60.
struct GuardStats {
    total: usize,
    per_minute: [usize; 60],
}

fn analyze(recs: &[Record]) -> HashMap<u32, GuardStats> {
    let mut stats: HashMap<u32, GuardStats> = HashMap::new();
    let mut current: u32 = 0;
    let mut fall_minute: Option<usize> = None;
    for r in recs {
        match &r.event {
            Event::BeginShift(id) => current = *id,
            Event::FellAsleep => {
                fall_minute = Some(minute_of(&r.ts));
            }
            Event::WokeUp => {
                if let Some(fall) = fall_minute.take() {
                    let wake = minute_of(&r.ts);
                    let e = stats.entry(current).or_insert(GuardStats {
                        total: 0,
                        per_minute: [0; 60],
                    });
                    for m in fall..wake {
                        e.total += 1;
                        e.per_minute[m] += 1;
                    }
                }
            }
        }
    }
    stats
}

/// Part A: (guard with most total asleep) * (that guard's most-frequent asleep minute).
fn strategy1(recs: &[Record]) -> Option<u32> {
    let stats = analyze(recs);
    // Guard with the most total minutes asleep.
    let (&best_id, best) = stats.iter().max_by_key(|(_, s)| s.total)?;
    // Among that guard's minutes, the one seen most often (lowest minute wins ties).
    let mut best_minute = 0usize;
    let mut best_count = 0usize;
    for (m, &c) in best.per_minute.iter().enumerate() {
        if c > best_count {
            best_count = c;
            best_minute = m;
        }
    }
    Some(best_id * best_minute as u32)
}

/// Part B: (guard, minute) pair seen asleep most often overall; id * minute.
/// Ties broken by smallest guard id, then smallest minute.
fn strategy2(recs: &[Record]) -> Option<u32> {
    let stats = analyze(recs);
    let mut best: Option<(usize, u32, usize)> = None; // (count, guard, minute)
    for (&id, s) in &stats {
        for (m, &c) in s.per_minute.iter().enumerate() {
            let better = match best {
                Some((bc, bid, bm)) => c > bc || (c == bc && (id, m) < (bid, bm)),
                None => true,
            };
            if better {
                best = Some((c, id, m));
            }
        }
    }
    best.map(|(_, id, m)| id * m as u32)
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
    let recs = parse_records(&input);
    match strategy1(&recs) {
        Some(v) => println!("Part A (guard*minute): {v}"),
        None => println!("Part A (guard*minute): none"),
    }
    match strategy2(&recs) {
        Some(v) => println!("Part B (guard*minute): {v}"),
        None => println!("Part B (guard*minute): none"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
[1518-11-01 00:00] Guard #10 begins shift
[1518-11-01 00:05] falls asleep
[1518-11-01 00:25] wakes up
[1518-11-01 00:30] falls asleep
[1518-11-01 00:55] wakes up
[1518-11-01 23:58] Guard #99 begins shift
[1518-11-02 00:40] falls asleep
[1518-11-02 00:50] wakes up
[1518-11-03 00:05] Guard #10 begins shift
[1518-11-03 00:24] falls asleep
[1518-11-03 00:29] wakes up
[1518-11-04 00:02] Guard #99 begins shift
[1518-11-04 00:36] falls asleep
[1518-11-04 00:46] wakes up
[1518-11-05 00:03] Guard #99 begins shift
[1518-11-05 00:45] falls asleep
[1518-11-05 00:55] wakes up";

    #[test]
    fn example_strategy1() {
        let recs = parse_records(EXAMPLE);
        assert_eq!(strategy1(&recs), Some(240));
    }

    #[test]
    fn example_strategy2() {
        let recs = parse_records(EXAMPLE);
        assert_eq!(strategy2(&recs), Some(4455));
    }
}