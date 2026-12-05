//! AoC 2016 Day 19: An Elephant Named Joseph.
//!
//! Elves sit in a circle numbered from 1; each brings one present. Starting
//! with the first Elf, they take turns stealing ALL presents from some other
//! Elf; an Elf down to zero presents is removed from the circle and does not
//! take turns, and the remaining Elves move in to keep the circle evenly
//! spaced. The live statement fixes Part One's orientation with its five-Elf
//! walkthrough: Elf 1 takes Elf 2's present, then (2 skipped) Elf 3 takes
//! Elf 4's, then (4 skipped) Elf 5 takes both of Elf 1's, and finally Elf 3
//! takes Elf 5's three — leaving position 3. So the target of a turn is the
//! closest surviving Elf at a HIGHER position, wrapping to the lowest after
//! the last position. Part Two instead targets the Elf directly across the
//! circle: with an odd number of Elves two sit across and the one on the
//! left is chosen, which the five-Elf walkthrough resolves to starting
//! position 2 (Elves 1, 2, 4, 2 act, and 2 keeps everything). Either way the
//! next turn goes to the actor's immediate surviving successor — and skips
//! further when the victim was that successor.

use std::env;
use std::fs;

/// Simulate the whole party where each stealer takes from the nearest
/// surviving Elf clockwise (higher label, wrapping), and return the starting
/// position of the Elf who ends with every present.
fn winner_left(n: usize) -> usize {
    assert!(n >= 1);
    // Doubly-linked circular list over labels 1..=n (index 0 unused); label
    // 1 wraps to n on its back edge, which plain i-1 would miss.
    let mut prev = (0..=n).map(|i| if i <= 1 { n } else { i - 1 }).collect::<Vec<_>>();
    let mut next = (0..=n).map(|i| if i == n { 1 } else { i + 1 }).collect::<Vec<_>>();
    let mut alive = vec![true; n + 1];

    let mut turn = 1usize;
    for _ in 0..n - 1 {
        let target = next[turn];
        // Take the victim out of the circle.
        next[prev[target]] = next[target];
        prev[next[target]] = prev[target];
        alive[target] = false;
        turn = next[turn];
    }
    (1..=n).find(|&i| alive[i]).unwrap()
}

/// Binary indexed tree over slot occupancy (1 = alive) supporting prefix
/// counts and "label of the k-th survivor" selection in O(log n).
struct Occupancy {
    tree: Vec<i64>,
}

impl Occupancy {
    fn all_alive(n: usize) -> Self {
        let mut tree = vec![0i64; n + 1];
        for i in 1..=n {
            let mut j = i;
            while j <= n {
                tree[j] += 1;
                j += j & j.wrapping_neg();
            }
        }
        Self { tree }
    }

    /// Number of survivors among labels 1..=idx.
    fn count_upto(&self, idx: usize) -> i64 {
        let mut total = 0i64;
        let mut j = idx;
        while j > 0 {
            total += self.tree[j];
            j -= j & j.wrapping_neg();
        }
        total
    }

    fn remove(&mut self, idx: usize) {
        let mut j = idx;
        while j < self.tree.len() {
            self.tree[j] -= 1;
            j += j & j.wrapping_neg();
        }
    }

    /// Label of the `k`-th survivor counting from 1 (1-indexed rank).
    fn kth(&self, k: i64) -> usize {
        let mut pos = 0usize;
        let mut rem = k;
        let mut step = self.tree.len().next_power_of_two() >> 1;
        while step > 0 {
            let candidate = pos + step;
            if candidate < self.tree.len() && self.tree[candidate] < rem {
                pos = candidate;
                rem -= self.tree[candidate];
            }
            step >>= 1;
        }
        pos + 1
    }
}

/// Simulate the whole party where each stealer takes from the Elf directly
/// across the circle (with an odd count, the left of the two across), and
/// return the starting position of the Elf who ends with every present.
fn winner_across(n: usize) -> usize {
    assert!(n >= 1);
    let mut occ = Occupancy::all_alive(n);
    let mut k = n as i64; // current survivor count
    let mut actor = 1usize;
    while k > 1 {
        let rank = occ.count_upto(actor); // survivors with labels <= actor
        let trank = ((rank - 1 + k / 2) % k) + 1;
        let victim = occ.kth(trank);
        // The next actor is the actor's immediate surviving successor; if
        // the victim WAS that successor, the turn continues past them.
        let s1_rank = (rank % k) + 1;
        let successor = occ.kth(s1_rank);
        let next_actor = if successor == victim {
            occ.kth((s1_rank % k) + 1)
        } else {
            successor
        };
        occ.remove(victim);
        k -= 1;
        actor = next_actor;
    }
    occ.kth(1)
}

fn load_input() -> String {
    let candidates = [
        env::current_dir().ok(),
        option_env!("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from),
    ]
    .into_iter()
    .flatten();
    for base in candidates {
        let path = base.join("input.txt");
        if let Ok(txt) = fs::read_to_string(&path) {
            return txt.trim_end().to_string();
        }
    }
    panic!("input.txt not found (cwd or CARGO_MANIFEST_DIR)");
}

fn main() {
    let input = load_input();
    let n: usize = input.trim().parse().expect("puzzle input is an integer");

    // Part One (live statement): "With the number of Elves given in your
    // puzzle input, which Elf gets all the presents?"
    println!("Part A (left-stealing winner) : {}", winner_left(n));

    // Part Two (live statement): "...instead steal presents from the Elf
    // directly across the circle. If two Elves are across the circle, the
    // one on the left (from the perspective of the stealer) is stolen from."
    println!("Part B (across-circle winner) : {}", winner_across(n));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live statement worked example (Part One): with five Elves the
    /// survivor starts in position 3 ("Elf 1 takes Elf 2's present ... Elf
    /// 3 takes Elf 5's three presents").
    #[test]
    fn statement_five_elves_left_winner_is_three() {
        assert_eq!(winner_left(5), 3);
    }

    /// Trivial degenerate parties follow directly from the rules.
    #[test]
    fn single_and_two_elves() {
        assert_eq!(winner_left(1), 1);
        assert_eq!(winner_left(2), 1);
    }

    /// Counts 1 through 30, each step-traced from the rule and reproduced by
    /// the independent Node cross-check (explicit present counts, forward
    /// scan for the victim among survivors).
    #[test]
    fn left_small_counts() {
        let expected = [
            1, 1, 3, 1, 3, 5, 7, 1, 3, 5, 7, 9, 11, 13, 15, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21,
            23, 25, 27, 29,
        ];
        for (i, &want) in expected.iter().enumerate() {
            assert_eq!(winner_left(i + 1), want, "n = {}", i + 1);
        }
    }

    /// Live statement worked example (Part Two): with five Elves the
    /// survivor starts in position 2 — Elves 1, 2, 4, then 2 act, matching
    /// the printed walkthrough turn by turn.
    #[test]
    fn statement_five_elves_across_winner_is_two() {
        assert_eq!(winner_across(5), 2);
    }

    /// Counts 1 through 40, each reproduced by the independent Node ring
    /// simulation (rebuilds the circle explicitly, victim at index k/2).
    #[test]
    fn across_small_table() {
        let expected = [
            1, 1, 3, 1, 2, 3, 5, 7, 9, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 13, 15, 17, 19, 21, 23, 25,
            27, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13,
        ];
        for (i, &want) in expected.iter().enumerate() {
            assert_eq!(winner_across(i + 1), want, "n = {}", i + 1);
        }
    }

    /// Larger counts reproduced by the independent Node ring simulation.
    #[test]
    fn across_larger_cross_check() {
        let pairs = [
            (64usize, 47usize),
            (100, 19),
            (127, 46),
            (128, 47),
            (200, 157),
            (255, 12),
            (256, 13),
            (500, 271),
            (1023, 294),
            (1024, 295),
            (2048, 1909),
            (3333, 1146),
            (4096, 1909),
            (5000, 3439),
            (8192, 1631),
        ];
        for (n, want) in pairs {
            assert_eq!(winner_across(n), want, "n = {n}");
        }
    }
}