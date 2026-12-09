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

/// Part-One insertion count, pinned verbatim: "a total of 2017 times,
/// inserting 2017 as its final operation, and ending with a total of 2018
/// values (including 0)."
pub const INSERTS_PART_ONE: usize = 2017;

/// The parsed step count, one pure unsigned integer. Framing whitespace is
/// tolerated; anything else — empty, non-digits, signs, decimals, multiple
/// blocks, overflow — yields None.
pub fn parse_steps(input: &str) -> Option<usize> {
    let t = input.trim();
    if t.is_empty() || !t.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    t.parse().ok()
}

/// Run the spinlock: start with a one-element circular buffer `[0]` marked
/// as the current position; `inserts` times over, step forward `steps`
/// positions (each step advancing one slot cyclically), insert the next new
/// value AFTER the stopped-on slot, and make the freshly inserted value the
/// new current position. Returns the completed buffer with 0 at index 0 and
/// the index of the last inserted value (the final current position).
pub fn spinlock(steps: usize, inserts: usize) -> (Vec<usize>, usize) {
    let mut buf = vec![0usize];
    let mut cur = 0usize; // index of the current position
    for v in 1..=inserts {
        // Advance `steps` slots cyclically from the current position.
        cur = (cur + steps) % buf.len();
        buf.insert(cur + 1, v);
        cur += 1; // the inserted value becomes the current position
    }
    (buf, cur)
}

/// Render a buffer the way the statement prints it: values joined by single
/// spaces, the current position wrapped in parentheses. Used to pin the
/// statement's walking frames verbatim.
#[cfg(test)]
pub fn render(buf: &[usize], cur: usize) -> String {
    let mut out = String::new();
    for (i, &v) in buf.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        if i == cur {
            out.push('(');
            out.push_str(&v.to_string());
            out.push(')');
        } else {
            out.push_str(&v.to_string());
        }
    }
    out
}

pub fn part_one(input: &str) -> Option<usize> {
    let steps = parse_steps(input)?;
    let (buf, cur) = spinlock(steps, INSERTS_PART_ONE);
    // "the value that will ultimately be after the last value written":
    // ring order reads left-to-right in storage order, so the successor of
    // the current position wraps to index 0 when needed.
    Some(buf[(cur + 1) % buf.len()])
}

/// Small helper for tests: the seven-value window centered on the given
/// value, shaped like the statement's neighborhood printout
/// ("1512 1134 151 (2017) 638 1513 851").
#[cfg(test)]
fn render_window(buf: &[usize], center_value: usize) -> String {
    let center = buf.iter().position(|&v| v == center_value).unwrap();
    let take = |d: i64| {
        let off = d.rem_euclid(buf.len() as i64) as usize;
        buf[(center + off) % buf.len()]
    };
    format!(
        "{} {} {} ({}) {} {} {}",
        take(-3),
        take(-2),
        take(-1),
        buf[center],
        take(1),
        take(2),
        take(3)
    )
}

/// Part-Two insertion count, pinned verbatim from the live page: "the
/// spinlock has just finished inserting its fifty millionth value
/// (50000000)."
pub const INSERTS_PART_TWO: u64 = 50_000_000;

/// The value sitting immediately after 0 right after `inserts` insertions
/// — i.e. the occupant of storage slot 1 ("What is the value after 0 the
/// moment 50000000 is inserted?").
///
/// Storage-slot arithmetic: an insertion landing on stopped-on slot s writes
/// the new value at index s+1, shifting everything at index >= s+1 right
/// by one. Only an insertion with s == 0 touches slot 1 — it LANDS the new
/// value there (shifting the former occupant to slot 2) — so the running
/// value-after-0 is simply the most recent v whose insertion stopped on
/// slot 0. (The very first insertion always stops on slot 0, because the
/// buffer holds one slot and every step wraps: `(0 + steps) % 1 == 0`,
/// which pins the initial value-after-0 to 1.) Track only (n, c): length
/// and current index; per-v work is one modular addition, so 50 million
/// insertions run in milliseconds instead of O(n^2) splicing.
pub fn part_two(steps: u64, inserts: u64) -> u64 {
    let mut n: u64 = 1;
    let mut c: u64 = 0;
    let mut after_zero: u64 = 0;
    for v in 1..=inserts {
        let s = (c + steps) % n;
        if s == 0 {
            after_zero = v;
        }
        c = s + 1; // the freshly inserted value becomes the current position
        n += 1;
    }
    after_zero
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every statement frame pinned verbatim from the live page (steps = 3):
    /// "(0), the initial state before any insertions." followed by the nine
    /// printed evolutions through the insertion of 9, including each
    /// parenthesized current position.
    #[test]
    fn statement_walking_frames() {
        let expected = [
            "(0)",
            "0 (1)",
            "0 (2) 1",
            "0 2 (3) 1",
            "0 2 (4) 3 1",
            "0 (5) 2 4 3 1",
            "0 5 2 4 3 (6) 1",
            "0 5 (7) 2 4 3 6 1",
            "0 5 7 2 4 3 (8) 6 1",
            "0 (9) 5 7 2 4 3 8 6 1",
        ];
        let (mut buf, mut cur) = spinlock(3, 0);
        for (i, want) in expected.iter().enumerate() {
            assert_eq!(&render(&buf, cur), want, "state after {i} insertions");
            // Step into the next iteration unless we just reached the last
            // printed frame.
            if i + 1 < expected.len() {
                let v = i + 1;
                cur = (cur + 3) % buf.len();
                buf.insert(cur + 1, v);
                cur += 1;
            }
        }
    }

    /// Step-count wording pinned: for v=1 the walk "(0 , 0 , 0)" visits
    /// three times through a 1-slot buffer; for v=2 "(0 , 1 , 0)"; for v=3
    /// "(1 , 0 , 2)". Re-derives those visit sequences from the same rule.
    #[test]
    fn stated_step_visits() {
        let visits = |steps: usize, start: usize, len: usize| -> Vec<usize> {
            let mut seen = Vec::new();
            let mut i = start;
            for _ in 0..steps {
                i = (i + 1) % len;
                seen.push(i);
            }
            seen
        };
        assert_eq!(visits(3, 0, 1), vec![0, 0, 0]);
        assert_eq!(visits(3, 1, 2), vec![0, 1, 0]);
        assert_eq!(visits(3, 1, 3), vec![2, 0, 1]);
    }

    /// Final neighborhood pin: "after 2017 insertions, the section of the
    /// circular buffer near the last insertion looks like this:
    /// 1512 1134 151 (2017) 638 1513 851 ... that would be 638." All seven
    /// printed values pinned verbatim.
    #[test]
    fn statement_final_window_steps_three() {
        let (buf, cur) = spinlock(3, INSERTS_PART_ONE);
        assert_eq!(buf[cur], INSERTS_PART_ONE, "2017 ends as current position");
        let w = render_window(&buf, INSERTS_PART_ONE);
        assert_eq!(w, "1512 1134 151 (2017) 638 1513 851");
        assert_eq!(part_one("3\n"), Some(638), "value after 2017 is 638");
    }

    /// Ring geometry: 2018 distinct values in total (statement: "ending
    /// with a total of 2018 values (including 0)"), 0 always stored first,
    /// and every inserted value appears exactly once.
    #[test]
    fn buffer_contents_are_a_permutation_of_zero_through_2017() {
        let (buf, _) = spinlock(3, INSERTS_PART_ONE);
        assert_eq!(buf.len(), INSERTS_PART_ONE + 1);
        assert_eq!(buf[0], 0);
        let mut sorted = buf.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..=INSERTS_PART_ONE).collect::<Vec<_>>());
    }

    /// steps = 0 never advances: insertions pile up straight after the
    /// current position, so the ring reads 0,1,2,…,n with each new value
    /// immediately behind the previous one.
    #[test]
    fn zero_steps_gives_sequential_insertion() {
        let (buf, cur) = spinlock(0, 5);
        assert_eq!(buf, vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(cur, 5);
    }

    #[test]
    fn parser_rejects_bad_inputs() {
        for bad in [
            "",
            "\n \t\n",
            "-3",
            "+3",
            "3.5",
            "3 4",       // two numbers
            "a3",
            "x",
            "99999999999999999999", // overflow past usize
        ] {
            assert_eq!(parse_steps(bad), None, "should reject {bad:?}");
            assert_eq!(part_one(bad), None);
        }
        assert_eq!(parse_steps("\n 349 \n"), Some(349));
    }

    /// The closed-form slot-1 tracker must agree with the full-ring
    /// simulation's `buf[1]` (value after 0) across many step counts and
    /// insertion depths — including the tiny buffers where every event is
    /// an s==0 land-and-shift. This is the direct guard against the
    /// "only s==0 matters" claim being wrong.
    #[test]
    fn part_two_matches_full_simulation() {
        for steps in [1u64, 2, 3, 5, 7, 13, 42, 97, 150, 349] {
            for inserts in [1u64, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 2017] {
                let (buf, _) = spinlock(steps as usize, inserts as usize);
                assert_eq!(
                    part_two(steps, inserts),
                    buf[1] as u64,
                    "steps={steps} inserts={inserts}"
                );
            }
        }
    }

    /// First insertion always lands on slot 0 ((0+steps)%1 == 0) and puts
    /// value 1 in slot 1: with exactly one insertion, value-after-0 is 1
    /// for ANY step count.
    #[test]
    fn first_insertion_always_lands_on_zero() {
        for steps in 0..200u64 {
            assert_eq!(part_two(steps, 1), 1);
        }
    }

    /// Real served input anchors: 4 raw bytes "349" + one trailing newline
    /// ("Your puzzle input is 349.").
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 4);
        assert_eq!(txt, "349\n");
        assert_eq!(parse_steps(&txt), Some(349));
    }
}

fn main() {
    let input = load_input();
    match parse_steps(&input) {
        Some(steps) => {
            let a = part_one(&input).expect("parsed steps");
            println!("Part A (value after the last insertion) : {}", a);
            let b = part_two(steps as u64, INSERTS_PART_TWO);
            println!("Part B (value after 0 post fifty millionth insertion) : {}", b);
        }
        None => {
            eprintln!("unparsable input");
            std::process::exit(1);
        }
    }
}