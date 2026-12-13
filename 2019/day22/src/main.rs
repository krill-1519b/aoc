use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shuffle {
    NewStack,
    Cut(i64),
    Increment(i64),
}

fn parse(line: &str) -> Shuffle {
    let line = line.trim();
    if line == "deal into new stack" {
        Shuffle::NewStack
    } else if let Some(rest) = line.strip_prefix("cut ") {
        Shuffle::Cut(rest.trim().parse().expect("cut amount"))
    } else if let Some(rest) = line.strip_prefix("deal with increment ") {
        Shuffle::Increment(rest.trim().parse().expect("increment"))
    } else {
        panic!("unknown technique: {line:?}");
    }
}

fn apply(deck: &mut Vec<i64>, op: &Shuffle) {
    let n = deck.len();
    match op {
        Shuffle::NewStack => deck.reverse(),
        // cut N keeps order: new[p] = old[(p + N) mod n], for either sign.
        Shuffle::Cut(c) => {
            let k = c.rem_euclid(n as i64) as usize;
            deck.rotate_left(k);
        }
        // k-th card dealt (0-based) lands at table position (k * inc) mod n.
        Shuffle::Increment(inc) => {
            let mut out = vec![0i64; n];
            for (j, &card) in deck.iter().enumerate() {
                out[(j * (*inc as usize)) % n] = card;
            }
            *deck = out;
        }
    }
}

fn shuffled(deck: &[i64], lines: &[&str]) -> Vec<i64> {
    let mut d = deck.to_vec();
    for line in lines {
        apply(&mut d, &parse(line));
    }
    d
}

/// Position map of one shuffle as an affine transform mod n:
/// after the technique, new[p] = old[f(p)]. i128 because a*b exceeds u64
/// for the Part Two deck size (~1.2e14).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Affine {
    a: i128,
    b: i128,
}

impl Affine {
    fn id() -> Self {
        Affine { a: 1, b: 0 }
    }
    /// self ∘ other: x ↦ self(other(x))
    fn compose(&self, other: &Self, n: i128) -> Self {
        Affine {
            a: self.a * other.a % n,
            b: (self.a * other.b + self.b) % n,
        }
    }
    fn apply_to(&self, x: i128, n: i128) -> i128 {
        (self.a * x + self.b).rem_euclid(n)
    }
    fn pow(&self, k: u128, n: i128) -> Self {
        let mut result = Affine::id();
        let mut base = *self;
        let mut e = k;
        while e > 0 {
            if e & 1 == 1 {
                result = base.compose(&result, n);
            }
            base = base.compose(&base, n);
            e >>= 1;
        }
        result
    }
}

fn modinv(x: i128, n: i128) -> i128 {
    let x = x.rem_euclid(n);
    let (mut old_r, mut r) = (x, n);
    let (mut old_s, mut s) = (1i128, 0);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }
    assert_eq!(old_r, 1, "increment {x} not invertible mod {n}");
    old_s.rem_euclid(n)
}

fn op_affine(op: &Shuffle, n: i128) -> Affine {
    match op {
        // p ↦ n-1-p
        Shuffle::NewStack => Affine { a: n - 1, b: n - 1 },
        // p ↦ p + c
        Shuffle::Cut(c) => Affine { a: 1, b: (*c as i128).rem_euclid(n) },
        // dealt card j lands at p = j*k, so f(p) = p * k^-1
        Shuffle::Increment(k) => Affine { a: modinv(*k as i128, n), b: 0 },
    }
}

/// Whole-shuffle position map: F(p) gives the factory-order index of the
/// card that ends up at position p after applying ops once (deck starts in
/// factory order, so deck[p] = F(p)). deck_i[p] = deck_{i-1}[S_i(p)], so the
/// FIRST op composes outermost: F = S_1 ∘ S_2 ∘ … ∘ S_m.
fn shuffle_map(ops: &[Shuffle], n: i128) -> Affine {
    let mut f = Affine::id();
    for op in ops {
        let s = op_affine(op, n);
        f = f.compose(&s, n);
    }
    f
}

fn load_input() -> String {
    for base in [std::env::current_dir().unwrap(), Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()] {
        let p = base.join("input.txt");
        if p.is_file() {
            return fs::read_to_string(p).expect("read input.txt");
        }
    }
    panic!("input.txt not found (cwd or manifest dir)");
}

fn main() {
    const DECK: i64 = 10007;
    const TARGET: i64 = 2019;
    let text = load_input();
    let ops: Vec<Shuffle> = text.lines().filter(|l| !l.trim().is_empty()).map(parse).collect();
    let mut deck: Vec<i64> = (0..DECK).collect();
    for op in &ops {
        apply(&mut deck, op);
    }
    let pos = deck.iter().position(|&c| c == TARGET).expect("target card lost");
    println!("Part A (position of card {TARGET} after one shuffle): {pos}");

    // Part Two: giant factory-order deck shuffled REPS times. The whole
    // shuffle is one affine position map; exponentiate it and read position
    // POSITION_B (deck starts ordered, so the card's number == its source
    // position).
    const DECK_B: i128 = 119_315_717_514_047;
    const REPS: u128 = 101_741_582_076_661;
    const POSITION_B: i128 = 2020;
    let f = shuffle_map(&ops, DECK_B).pow(REPS, DECK_B);
    println!(
        "Part B (number at position {POSITION_B} after {REPS} shuffles): {}",
        f.apply_to(POSITION_B, DECK_B)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ten() -> Vec<i64> {
        (0..10).collect()
    }

    #[test]
    fn statement_combined_examples() {
        assert_eq!(
            shuffled(&ten(), &["deal with increment 7", "deal into new stack", "deal into new stack"]),
            vec![0, 3, 6, 9, 2, 5, 8, 1, 4, 7]
        );
        assert_eq!(
            shuffled(&ten(), &["cut 6", "deal with increment 7", "deal into new stack"]),
            vec![3, 0, 7, 4, 1, 8, 5, 2, 9, 6]
        );
        assert_eq!(
            shuffled(&ten(), &["deal with increment 7", "deal with increment 9", "cut -2"]),
            vec![6, 3, 0, 7, 4, 1, 8, 5, 2, 9]
        );
        assert_eq!(
            shuffled(
                &ten(),
                &[
                    "deal into new stack",
                    "cut -2",
                    "deal with increment 7",
                    "cut 8",
                    "cut -4",
                    "deal with increment 7",
                    "cut 3",
                    "deal with increment 9",
                    "deal with increment 3",
                    "cut -1",
                ]
            ),
            vec![9, 2, 5, 8, 1, 4, 7, 0, 3, 6]
        );
    }

    #[test]
    fn single_techniques_match_statement_tables() {
        // cut 3 / cut -4 tables from the statement.
        assert_eq!(shuffled(&ten(), &["cut 3"]), vec![3, 4, 5, 6, 7, 8, 9, 0, 1, 2]);
        assert_eq!(shuffled(&ten(), &["cut -4"]), vec![6, 7, 8, 9, 0, 1, 2, 3, 4, 5]);
        // deal with increment 3 worked frame ends at 0 7 4 1 8 5 2 9 6 3.
        assert_eq!(shuffled(&ten(), &["deal with increment 3"]), vec![0, 7, 4, 1, 8, 5, 2, 9, 6, 3]);
        // deal into new stack reverses.
        assert_eq!(shuffled(&ten(), &["deal into new stack"]), vec![9, 8, 7, 6, 5, 4, 3, 2, 1, 0]);
    }

    const LONG_OPS: [&str; 10] = [
        "deal into new stack",
        "cut -2",
        "deal with increment 7",
        "cut 8",
        "cut -4",
        "deal with increment 7",
        "cut 3",
        "deal with increment 9",
        "deal with increment 3",
        "cut -1",
    ];

    #[test]
    fn affine_map_matches_simulation() {
        // F(p) must equal the card number at position p after one shuffle
        // of a factory-order deck.
        let ops: Vec<Shuffle> = LONG_OPS.iter().map(|l| parse(l)).collect();
        let f = shuffle_map(&ops, 10);
        let sim = shuffled(&ten(), &LONG_OPS);
        for p in 0..10i128 {
            assert_eq!(f.apply_to(p, 10), sim[p as usize] as i128, "position {p}");
        }
    }

    #[test]
    fn affine_power_matches_repeated_simulation() {
        // F^K on a factory-order deck == applying the shuffle K times.
        let ops: Vec<Shuffle> = LONG_OPS.iter().map(|l| parse(l)).collect();
        let f = shuffle_map(&ops, 10);
        for k in 1..=5u128 {
            let fk = f.pow(k, 10);
            let mut sim = ten();
            for _ in 0..k {
                for op in &ops {
                    apply(&mut sim, op);
                }
            }
            for p in 0..10i128 {
                assert_eq!(fk.apply_to(p, 10), sim[p as usize] as i128, "k={k} pos={p}");
            }
        }
    }

    #[test]
    fn double_reverse_is_identity() {
        let ops = [parse("deal into new stack"), parse("deal into new stack")];
        let f = shuffle_map(&ops, 10);
        assert_eq!(f, Affine::id());
    }
}