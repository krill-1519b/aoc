use std::env;
use std::fs;
use std::path::PathBuf;

fn load_input() -> String {
    for base in [
        PathBuf::from("."),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    ] {
        let p = base.join("input.txt");
        if let Ok(s) = fs::read_to_string(&p) {
            return s;
        }
    }
    eprintln!("could not find input.txt");
    std::process::exit(1);
}

/// The ensemble pinned by the statement: "There are sixteen programs in
/// total, named a through p."
pub const PROGRAMS: usize = 16;

/// The parsed dance, one item per recorded move. Framing whitespace around
/// moves is tolerated; anything else — unknown or uppercase command letters,
/// missing payloads, extra slashes, out-of-range positions (the line has
/// exactly slots 0..=15), partner names outside a..p, a program partnering
/// itself, junk tokens — yields None from `parse_dance`.
#[derive(Debug, PartialEq, Eq)]
pub enum Move {
    /// `sX` — X programs move from the end to the front, maintaining order.
    Spin(u32),
    /// `xA/B` — programs at POSITIONS A and B swap places.
    Exchange(usize, usize),
    /// `pA/B` — programs NAMED A and B swap places.
    Partner(char, char),
}

pub fn parse_dance(input: &str) -> Option<Vec<Move>> {
    // A dance may span lines (blank framing lines aside); it is never a
    // multi-part program, so surviving lines join on the comma separator.
    let joined: String = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(",");
    if joined.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for tok in joined.split(',') {
        let t = tok.trim();
        if t.len() < 2 {
            return None;
        }
        let payload = &t[1..];
        match t.as_bytes()[0] {
            b's' => {
                // Spin: exactly `sX` with X pure ASCII digits (no sign, no
                // interior whitespace). Magnitude is unconstrained beyond
                // u32 because moving X+len programs == moving X on a line of
                // length len.
                if payload.is_empty() || !payload.bytes().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                let x: u32 = payload.parse().ok()?;
                out.push(Move::Spin(x));
            }
            b'x' => {
                // Exchange: exactly one '/', two non-empty fields, digits
                // only, both slots within 0..=15.
                let parts: Vec<&str> = payload.split('/').collect();
                if parts.len() != 2 || parts.iter().any(|f| f.is_empty()) {
                    return None;
                }
                if !parts
                    .iter()
                    .all(|f| f.bytes().all(|c| c.is_ascii_digit()))
                {
                    return None;
                }
                let a: usize = parts[0].parse().ok()?;
                let b: usize = parts[1].parse().ok()?;
                if a >= PROGRAMS || b >= PROGRAMS {
                    return None;
                }
                out.push(Move::Exchange(a, b));
            }
            b'p' => {
                // Partner: exactly one '/', two single lowercase names, both
                // among a..p, and distinct (no self-partner).
                let parts: Vec<&str> = payload.split('/').collect();
                if parts.len() != 2
                    || !parts
                        .iter()
                        .all(|f| f.len() == 1 && f.bytes().next().is_some_and(|c| c.is_ascii_lowercase()))
                {
                    return None;
                }
                let a = parts[0].as_bytes()[0] as char;
                let b = parts[1].as_bytes()[0] as char;
                if !(('a'..='p').contains(&a) && ('a'..='p').contains(&b)) || a == b {
                    return None;
                }
                out.push(Move::Partner(a, b));
            }
            _ => return None,
        }
    }
    Some(out)
}

/// Apply one move. The line is indexed by POSITION; labels are the original
/// positions (0 == program "a"), which lets the same function drive both the
/// real dance and the permutation math.
pub fn apply_move(line: &mut [u8], mv: &Move) {
    match mv {
        Move::Spin(x) => {
            // Moving X programs from the end to the front (order preserved)
            // is a right rotation by X: `s3 on abcde produces cdeab`.
            line.rotate_right((*x as usize) % line.len());
        }
        Move::Exchange(a, b) => line.swap(*a, *b),
        Move::Partner(a, b) => {
            let ia = line.iter().position(|&c| c == *a as u8 - b'a' as u8).unwrap();
            let ib = line.iter().position(|&c| c == *b as u8 - b'a' as u8).unwrap();
            line.swap(ia, ib);
        }
    }
}

/// Run the whole dance on the stated opening line ("a stands in position 0,
/// b stands in position 1, and so on until p, which stands in position 15")
/// and render the result back as names.
fn run_dance(moves: &[Move], times: u64) -> Vec<char> {
    let mut line: Vec<u8> = (0..PROGRAMS as u8).collect();
    for _ in 0..times {
        for mv in moves {
            apply_move(&mut line, mv);
        }
    }
    line.iter().map(|&l| (b'a' + l) as char).collect()
}

pub fn part_one(input: &str) -> Option<String> {
    let moves = parse_dance(input)?;
    Some(run_dance(&moves, 1).into_iter().collect())
}

/// Safety bound on the period search (see `dance_period`). Far above any
/// plausible pass period; hitting it means bail out instead of looping.
pub const PERIOD_SEARCH_CAP: u64 = 1_000_000;

/// Length of the purely-periodic orbit produced by re-running the dance
/// from the opening line. Every recorded move is a BIJECTION on lines
/// (rotations, slot swaps, and name-keyed label swaps are all invertible),
/// so a full pass is a permutation of the arrangement state space and
/// every orbit is a pure cycle: the opening state sits ON the cycle, and
/// counting passes until the line returns to its start yields the exact
/// period. (The pass transform is NOT a fixed slot permutation — partner
/// moves key off program NAMES — so the period comes from orbit simulation.)
pub fn dance_period(moves: &[Move]) -> Option<u64> {
    let start: Vec<u8> = (0..PROGRAMS as u8).collect();
    let mut cur = start.clone();
    let mut period = 0u64;
    loop {
        for mv in moves {
            apply_move(&mut cur, mv);
        }
        period += 1;
        if cur == start {
            return Some(period);
        }
        if period >= PERIOD_SEARCH_CAP {
            return None;
        }
    }
}

/// Dance the same choreography `reps` times. Only the residue modulo the
/// pass period matters, so huge rep counts stay cheap and exact (the
/// period claim itself is verified in-test against blind re-runs).
pub fn part_two(input: &str, reps: u64) -> Option<String> {
    let moves = parse_dance(input)?;
    let period = dance_period(&moves)?;
    Some(run_dance(&moves, reps % period).into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement pins, taken verbatim from the live page. The illustration
    /// uses FIVE programs ("with only five programs standing in a line
    /// (abcde)"), so the five-slot lines here carry labels 0..=4 == a..=e;
    /// `apply_move` is line-length agnostic.
    #[test]
    fn statement_spin_pin() {
        // "For example, s3 on abcde produces cdeab."
        let mut line = vec![0u8, 1, 2, 3, 4];
        apply_move(&mut line, &Move::Spin(3));
        assert_eq!(line, vec![2, 3, 4, 0, 1], "cdeab");
    }

    /// The full five-program walk, every frame pinned verbatim: s1 ->
    /// "eabcd" ; x3/4 -> "eabdc" ; pe/b -> "baedc" ; "After finishing their
    /// dance, the programs end up in order baedc."
    #[test]
    fn statement_five_program_walk() {
        let dance = parse_dance("s1,x3/4,pe/b").expect("statement example parses");
        assert_eq!(
            dance,
            vec![Move::Spin(1), Move::Exchange(3, 4), Move::Partner('e', 'b')]
        );
        let mut line = vec![0u8, 1, 2, 3, 4];
        for mv in &dance {
            apply_move(&mut line, mv);
        }
        assert_eq!(line, vec![1, 0, 4, 3, 2], "final baedc");
        // And the intermediate frames themselves.
        let mut l = vec![0u8, 1, 2, 3, 4];
        apply_move(&mut l, &Move::Spin(1));
        assert_eq!(l, vec![4, 0, 1, 2, 3], "frame eabcd");
        apply_move(&mut l, &Move::Exchange(3, 4));
        assert_eq!(l, vec![4, 0, 1, 3, 2], "frame eabdc");
        apply_move(&mut l, &Move::Partner('e', 'b'));
        assert_eq!(l, vec![1, 0, 4, 3, 2], "frame baedc");
    }

    /// Opening setup pinned: "a stands in position 0, b stands in position
    /// 1, and so on until p, which stands in position 15."
    #[test]
    fn opening_positions() {
        let line: Vec<u8> = (0..PROGRAMS as u8).collect();
        for i in 0..PROGRAMS {
            assert_eq!((line[i] as u8) + b'a', (b'a' + i as u8), "program at slot {i}");
        }
    }

    /// Exchange acts on POSITIONS, partner acts on NAMES — they diverge in
    /// the statement's "eabdc" frame (labels [4,0,1,3,2] == e a b d c):
    /// swapping slots 0 and 1 moves e and a, while swapping NAMED a and b
    /// hits slots 1 and 2.
    #[test]
    fn exchange_by_position_partner_by_name() {
        let mut xf = vec![4u8, 0, 1, 3, 2]; // eabdc
        apply_move(&mut xf, &Move::Exchange(0, 1));
        assert_eq!(xf, vec![0, 4, 1, 3, 2], "slot-swap: e <-> a");

        let mut pf = vec![4u8, 0, 1, 3, 2]; // eabdc
        apply_move(&mut pf, &Move::Partner('a', 'b'));
        assert_eq!(pf, vec![4, 1, 0, 3, 2], "name-swap: a <-> b");

        assert_ne!(xf, pf, "slot-swap and name-swap must differ here");

        // Where the two interpretations coincide, results agree too:
        // partners sitting in adjacent slots swap like a slot-swap.
        let mut nq = vec![4u8, 0, 1, 3, 2];
        apply_move(&mut nq, &Move::Partner('d', 'c')); // names at slots 3,4
        let mut xq = vec![4u8, 0, 1, 3, 2];
        apply_move(&mut xq, &Move::Exchange(3, 4)); // same slots
        assert_eq!(xq, vec![4, 0, 1, 2, 3], "both swaps yield eabdc -> eabcd");
        assert_eq!(nq, xq);
    }

    /// Spin magnitude reduction: only len distinct programs can move end to
    /// front, so s(X + k*len) == sX. Pinned via equivalence of results, plus
    /// direct frames from the statement rule ("moves X programs from the end
    /// to the front, but maintain their order otherwise").
    #[test]
    fn spin_is_right_rotation_by_x() {
        for x in 0..12u32 {
            let mut a: Vec<u8> = (0..PROGRAMS as u8).collect();
            let mut b: Vec<u8> = (0..PROGRAMS as u8).collect();
            apply_move(&mut a, &Move::Spin(x));
            apply_move(&mut b, &Move::Spin(x + 16));
            assert_eq!(a, b, "s{x} must equal s{} on 16 slots", x + 16);
        }
        let mut l: Vec<u8> = (0..PROGRAMS as u8).collect();
        apply_move(&mut l, &Move::Spin(1));
        assert_eq!(l[0], 15, "s1 lifts the last program to the front");
        let mut l2: Vec<u8> = (0..PROGRAMS as u8).collect();
        apply_move(&mut l2, &Move::Spin(2));
        assert_eq!(&l2[..2], &[14, 15], "s2 lifts the last two, in order");
        let mut l5: Vec<u8> = (0..PROGRAMS as u8).collect();
        apply_move(&mut l5, &Move::Spin(3));
        assert_eq!(&l5[..3], &[13, 14, 15], "s3 lifts the last three, in order");
    }

    #[test]
    fn parser_rejects_bad_dances() {
        for bad in [
            "",
            "\n \t\n",
            ",",                 // empty token
            "a",                 // unknown move letter
            "S1",                // uppercase command
            "q1",                // another unknown command
            "s",                 // missing payload
            "x3",                // missing /B
            "x3/4/",             // trailing slash (empty field)
            "x/4",               // leading slash (empty field)
            "x3//4",             // doubled slash
            "x16/0",             // position out of range (only slots 0..=15)
            "x0/99",             // position past the line
            "x3/4x",             // junk suffix
            "pa/a",              // partnering yourself
            "pz/qy",             // hmm — q is not among a..p
            "pxy/zw",            // multi-character names
            "pA/b",              // uppercase name
            "s1,,x3/4",          // interior blank token
            "s-1",               // signed spin
            "s1.5",              // decimal spin
            "x3,4",              // bare numbers are not moves
            "x03a/4",            // junk inside a position field
        ] {
            assert_eq!(parse_dance(bad), None, "should reject {bad:?}");
        }
        // Framing whitespace / wrapped-line variants of a valid dance are
        // accepted.
        assert_eq!(
            parse_dance("\n  s1 , x3/4\n pe/b \n"),
            Some(vec![Move::Spin(1), Move::Exchange(3, 4), Move::Partner('e', 'b')])
        );
    }

    /// Real served input anchors: one line of 10000 comma-separated moves
    /// plus a single trailing newline (48549 bytes), move census
    /// x=4714 s=3126 p=2160, opening and closing moves pinned verbatim.
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 48549);
        let body = txt.strip_suffix('\n').expect("one trailing newline");
        assert!(!body.contains('\n'), "single-line dance");
        let moves = parse_dance(&txt).expect("parses");
        assert_eq!(moves.len(), 10000);
        let (mut sx, mut ss, mut sp) = (0u32, 0u32, 0u32);
        for m in &moves {
            match m {
                Move::Exchange(..) => sx += 1,
                Move::Spin(..) => ss += 1,
                Move::Partner(..) => sp += 1,
            }
        }
        assert_eq!((sx, ss, sp), (4714, 3126, 2160));
        assert_eq!(moves.first(), Some(&Move::Exchange(13, 7)));
        assert_eq!(moves.last(), Some(&Move::Spin(5)));
    }

    /// The period claim must hold on the real choreography: for small rep
    /// counts, dancing `reps` times outright equals dancing `reps mod P`
    /// times after a full-period return is verified independently.
    #[test]
    fn period_reduces_rep_counts() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        let moves = parse_dance(&txt).expect("parses");
        // Independently reproduced by a separate Node implementation over
        // the same bytes: the orbit of the real choreography closes after
        // exactly 44 passes (1e9 mod 44 == 32).
        let period = dance_period(&moves).expect("orbit closes within cap");
        assert_eq!(period, 44);
        assert!(period > 1, "a 10000-move dance does not have period 1");
        // Direct evidence the orbit really closes at `period`: pass count
        // just short of it must NOT be back at the opening line.
        let near = run_dance(&moves, period.saturating_sub(1));
        let start_str = "abcdefghijklmnop";
        assert_ne!(near.into_iter().collect::<String>(), start_str);
        for reps in [0u64, 1, 2, 3, 5, 8, 13, 21, 34, 55] {
            let blind = run_dance(&moves, reps);
            let reduced = run_dance(&moves, reps % period);
            assert_eq!(
                blind.into_iter().collect::<String>(),
                reduced.into_iter().collect::<String>(),
                "reps {reps} (period {period})"
            );
        }
    }

    /// Closed-form period pins on tiny choreographies:
    ///  - "s1" right-rotates the 16-slot line by 1 per pass, period 16:
    ///    after n passes slot pos holds label (pos-n) mod 16 — mirrored on
    ///    the statement's five-program frames (s1 twice on abcde gives
    ///    deabc, i.e. (0-2) mod 5 == 3 == 'd'), so eight passes yield
    ///    "ijklmnopabcdefgh" and sixteen restore identity;
    ///  - "pa/b" is an involution, period 2: odd reps flip, even restore.
    #[test]
    fn closed_form_period_pins() {
        assert_eq!(part_two("s1", 8), Some("ijklmnopabcdefgh".into()));
        assert_eq!(part_two("s1", 16), Some("abcdefghijklmnop".into()));
        assert_eq!(part_two("pa/b", 1), Some("bacdefghijklmnop".into()));
        assert_eq!(part_two("pa/b", 2), Some("abcdefghijklmnop".into()));
        assert_eq!(part_two("pa/b", 1_000_000_001), Some("bacdefghijklmnop".into()));
    }

    /// Part-Two statement pin verbatim from the live page: "their second
    /// dance would begin with the order baedc, and use the same dance moves:
    /// s1, a spin of size 1: cbaed. x3/4, swapping the last two programs:
    /// cbade. pe/b, swapping programs e and b: ceadb."
    #[test]
    fn statement_second_dance_frames() {
        let dance = parse_dance("s1,x3/4,pe/b").expect("statement example parses");
        let mut line = vec![1u8, 0, 4, 3, 2]; // baedc
        apply_move(&mut line, &Move::Spin(1));
        assert_eq!(line, vec![2, 1, 0, 4, 3], "frame cbaed");
        apply_move(&mut line, &Move::Exchange(3, 4));
        assert_eq!(line, vec![2, 1, 0, 3, 4], "frame cbade");
        apply_move(&mut line, &Move::Partner('e', 'b'));
        assert_eq!(line, vec![2, 4, 0, 3, 1], "frame ceadb");
    }

    /// Real-input end-to-end anchors for both parts (answers independently
    /// reproduced by a separate Node implementation over the same bytes):
    /// one pass -> kpbodeajhlicngmf ; one billion passes (rem 32 of period
    /// 44) -> ahgpjdkcbfmneloi.
    #[test]
    fn real_input_answers() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_one(&txt), Some("kpbodeajhlicngmf".into()));
        assert_eq!(part_two(&txt, BILLION), Some("ahgpjdkcbfmneloi".into()));
    }
}

/// Part-Two rep count, pinned verbatim: "including the first dance, a total
/// of one billion (1000000000) times" — the first dance included, so this
/// many full passes from the opening line.
pub const BILLION: u64 = 1_000_000_000;

fn main() {
    let input = load_input();
    match part_one(&input) {
        Some(final_order) => {
            println!("Part A (program order after the dance) : {}", final_order);
        }
        None => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
    match part_two(&input, BILLION) {
        Some(final_order) => {
            println!(
                "Part B (program order after one billion dances) : {}",
                final_order
            );
        }
        None => {
            eprintln!("period search failed or unparsable input");
            std::process::exit(1);
        }
    }
}