use std::fs;

/// Base pattern whose values each repeat (position + 1) times per output
/// column; the whole pattern is then shifted left by one (skip its first
/// value exactly once).
const BASE: [i64; 4] = [0, 1, 0, -1];

fn parse_signal(text: &str) -> Vec<i64> {
    text.trim()
        .chars()
        .map(|c| c.to_digit(10).expect("signal digit") as i64)
        .collect()
}

/// Keep only the ones digit of a possibly negative integer. The statement's
/// worked example pins this down: column 0 of phase 1 sums to -4 and yields
/// 4, so it is abs-then-mod, not mathematical mod (-4 would be 6 there).
fn digit(x: i64) -> i64 {
    x.abs() % 10
}

/// One FFT phase: output element i multiplies input element j by
/// BASE[(j+1)/(i+1) % 4]. Derived from the statement's worked rows: e.g.
/// column 0 gets 1,0,-1,0,... and column 1 gets 0,1,1,0,0,-1,-1,0,...
fn phase(input: &[i64]) -> Vec<i64> {
    let n = input.len();
    (0..n)
        .map(|i| {
            let rep = i as i64 + 1;
            let mut sum = 0;
            for (j, &v) in input.iter().enumerate() {
                sum += v * BASE[(((j as i64 + 1) / rep) % 4) as usize];
            }
            digit(sum)
        })
        .collect()
}

fn fft(signal: &[i64], phases: usize) -> Vec<i64> {
    let mut cur = signal.to_vec();
    for _ in 0..phases {
        cur = phase(&cur);
    }
    cur
}

fn digits_to_string(list: &[i64]) -> String {
    list.iter()
        .map(|&d| char::from_digit(d as u32, 10).expect("digit"))
        .collect()
}

/// Part Two: the signal is `base` repeated `repeats` times; the message
/// offset (first seven digits of `base`) points into the second half. For
/// any output column i >= n/2 the multiplier BASE[(j+1)/(i+1) % 4] is 0 for
/// every j < i and exactly 1 for every j >= i (the quotient (j+1)/(i+1) can
/// only be 1 because n <= 2i), so each phase collapses to a suffix sum mod
/// 10 that never reaches before the offset. Running that collapse `phases`
/// times over just the tail yields the digits at the offset.
fn part_b(base: &[i64], repeats: usize, phases: usize) -> String {
    let offset: usize = base[..7].iter().fold(0, |acc, &d| acc * 10 + d as usize);
    let n = base.len() * repeats;
    assert!(
        offset >= n / 2,
        "offset {offset} not past the midpoint of {n} digits"
    );
    let mut tail: Vec<i64> = (offset..n).map(|p| base[p % base.len()]).collect();
    for _ in 0..phases {
        let mut run = 0;
        for v in tail.iter_mut().rev() {
            run = (run + *v) % 10;
            *v = run;
        }
    }
    digits_to_string(&tail[..8])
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
    let signal = parse_signal(&load_input());
    let final_list = fft(&signal, 100);
    println!(
        "Part A (first eight digits after 100 phases): {}",
        digits_to_string(&final_list[..8])
    );
    println!(
        "Part B (eight-digit message at the offset): {}",
        part_b(&signal, 10000, 100)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_extracts_ones_place() {
        assert_eq!(digit(38), 8);
        // Statement: "-17 becomes 7"; and phase-1 column 0 sums to -4 -> 4.
        assert_eq!(digit(-17), 7);
        assert_eq!(digit(-4), 4);
        assert_eq!(digit(0), 0);
    }

    #[test]
    fn statement_four_phase_walkthrough() {
        let sig = parse_signal("12345678");
        assert_eq!(digits_to_string(&fft(&sig, 1)), "48226158");
        assert_eq!(digits_to_string(&fft(&sig, 2)), "34040438");
        assert_eq!(digits_to_string(&fft(&sig, 3)), "03415518");
        assert_eq!(digits_to_string(&fft(&sig, 4)), "01029498");
    }

    #[test]
    fn statement_hundred_phase_examples() {
        let cases = [
            ("80871224585914546619083218645595", "24176176"),
            ("19617804207202209144916044189917", "73745418"),
            ("69317163492948606335995924319873", "52432133"),
        ];
        for (input, expected) in cases {
            let sig = parse_signal(input);
            assert_eq!(
                digits_to_string(&fft(&sig, 100)[..8]),
                expected,
                "input {input}"
            );
        }
    }

    #[test]
    fn statement_part_two_examples() {
        let cases = [
            ("03036732577212944063491565474664", "84462026"),
            ("02935109699940807407585447034323", "78725270"),
            ("03081770884921959731165446850517", "53553731"),
        ];
        for (input, expected) in cases {
            let sig = parse_signal(input);
            assert_eq!(part_b(&sig, 10000, 100), expected, "input {input}");
        }
    }

    #[test]
    fn suffix_collapse_mechanic_by_hand() {
        // The Part Two collapse is repeated backwards cumulative sums mod 10.
        // Round 1 on [1,2,3]: [6,5,3]; round 2: [(6+5+3)=14->4, 8, 3].
        let mut tail = vec![1, 2, 3];
        for _ in 0..2 {
            let mut run = 0;
            for v in tail.iter_mut().rev() {
                run = (run + *v) % 10;
                *v = run;
            }
        }
        assert_eq!(digits_to_string(&tail), "483");
    }
}