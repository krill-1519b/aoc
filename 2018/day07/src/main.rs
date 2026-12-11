use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap, HashMap};
use std::env;
use std::fs;

/// Parse "Step X must be finished before step Y can begin." into edges X -> Y.
fn parse_edges(input: &str) -> Vec<(char, char)> {
    input
        .lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            // expects: Step X must ... before step Y can begin.
            if w.next()? != "Step" {
                return None;
            }
            let from = w.next()?.chars().next()?;
            // skip "must", "be", "finished", "before", "step"
            for _ in 0..5 {
                w.next()?;
            }
            let to = w.next()?.chars().next()?;
            Some((from, to))
        })
        .collect()
}

/// Part A: complete every step, always choosing the alphabetically-first ready step.
fn completion_order(edges: &[(char, char)]) -> String {
    let mut nodes: BTreeSet<char> = BTreeSet::new();
    let mut indeg: HashMap<char, usize> = HashMap::new();
    let mut succs: HashMap<char, Vec<char>> = HashMap::new();
    for &(a, b) in edges {
        nodes.insert(a);
        nodes.insert(b);
        *indeg.entry(b).or_insert(0) += 1;
        succs.entry(a).or_default().push(b);
    }
    for &n in &nodes {
        indeg.entry(n).or_insert(0);
    }

    let mut ready: BinaryHeap<Reverse<char>> = BinaryHeap::new();
    for (&n, &d) in &indeg {
        if d == 0 {
            ready.push(Reverse(n));
        }
    }

    let mut order = String::new();
    while let Some(Reverse(n)) = ready.pop() {
        order.push(n);
        if let Some(ss) = succs.get(&n) {
            for &m in ss {
                let d = indeg.get_mut(&m).unwrap();
                *d -= 1;
                if *d == 0 {
                    ready.push(Reverse(m));
                }
            }
        }
    }
    order
}

/// Part B: `workers` simultaneous workers; a step of letter c takes
/// `base + (c - 'A' + 1)` seconds. Ready steps start alphabetically the
/// moment a worker frees up; a step counts as done when its full duration
/// has elapsed. Returns the second at which the last step completes.
fn parallel_time(edges: &[(char, char)], workers: usize, base: usize) -> usize {
    let mut nodes: BTreeSet<char> = BTreeSet::new();
    let mut indeg: HashMap<char, usize> = HashMap::new();
    let mut succs: HashMap<char, Vec<char>> = HashMap::new();
    for &(a, b) in edges {
        nodes.insert(a);
        nodes.insert(b);
        *indeg.entry(b).or_insert(0) += 1;
        succs.entry(a).or_default().push(b);
    }
    for &n in &nodes {
        indeg.entry(n).or_insert(0);
    }
    let total = nodes.len();

    // Each worker slot: (step, finish_second). None = idle.
    let mut busy: Vec<Option<(char, usize)>> = vec![None; workers];
    let mut started: BTreeSet<char> = BTreeSet::new();
    let mut done_count = 0usize;
    let mut now = 0usize;

    loop {
        // 1) Completions landing exactly at `now` free their workers.
        for slot in busy.iter_mut() {
            if let Some((step, finish)) = *slot {
                if finish == now {
                    *slot = None;
                    done_count += 1;
                    if let Some(ss) = succs.get(&step) {
                        for &m in ss {
                            let d = indeg.get_mut(&m).unwrap();
                            *d -= 1;
                        }
                    }
                }
            }
        }
        if done_count == total {
            return now;
        }
        // 2) Fill idle workers with alphabetically-first ready steps.
        for slot in busy.iter_mut() {
            if slot.is_some() {
                continue;
            }
            let next = nodes.iter().find(|&&n| {
                indeg[&n] == 0 && !started.contains(&n)
            });
            match next {
                Some(&n) => {
                    let dur = base + (n as usize - 'A' as usize + 1);
                    *slot = Some((n, now + dur));
                    started.insert(n);
                }
                None => break,
            }
        }
        // 3) Advance to the next completion event.
        now = busy
            .iter()
            .filter_map(|s| s.map(|(_, f)| f))
            .min()
            .expect("idle workers but no progress (cycle?)");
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
    let edges = parse_edges(&input);
    println!("Part A (completion order): {}", completion_order(&edges));
    println!(
        "Part B (parallel seconds, 5 workers): {}",
        parallel_time(&edges, 5, 60)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_completion_order() {
        let edges = parse_edges(
            "Step C must be finished before step A can begin.\n\
             Step C must be finished before step F can begin.\n\
             Step A must be finished before step B can begin.\n\
             Step A must be finished before step D can begin.\n\
             Step B must be finished before step E can begin.\n\
             Step D must be finished before step E can begin.\n\
             Step F must be finished before step E can begin.",
        );
        assert_eq!(completion_order(&edges), "CABDFE");
    }

    #[test]
    fn example_parallel_time() {
        // Statement example: 2 workers, durations reduced by 60 (base 0) -> 15 seconds.
        let edges = parse_edges(
            "Step C must be finished before step A can begin.\n\
             Step C must be finished before step F can begin.\n\
             Step A must be finished before step B can begin.\n\
             Step A must be finished before step D can begin.\n\
             Step B must be finished before step E can begin.\n\
             Step D must be finished before step E can begin.\n\
             Step F must be finished before step E can begin.",
        );
        assert_eq!(parallel_time(&edges, 2, 0), 15);
    }
}