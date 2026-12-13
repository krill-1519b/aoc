use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Nop,
    Acc,
    Jmp,
}

fn parse(input: &str) -> Vec<(Op, i64)> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (op, arg) = l.trim().split_once(' ').unwrap();
            let op = match op {
                "nop" => Op::Nop,
                "acc" => Op::Acc,
                "jmp" => Op::Jmp,
                other => panic!("unknown op {other}"),
            };
            (op, arg.parse().unwrap())
        })
        .collect()
}

enum Halt {
    Loop(i64),  // accumulator when an instruction runs a second time
    Ended(i64), // accumulator after the last instruction
}

/// Run the program; stop when an instruction repeats or the program ends.
fn run(program: &[(Op, i64)]) -> Halt {
    let mut pc: i64 = 0;
    let mut acc: i64 = 0;
    let mut seen = vec![false; program.len()];
    loop {
        if pc < 0 || pc as usize >= program.len() {
            return Halt::Ended(acc);
        }
        let i = pc as usize;
        if seen[i] {
            return Halt::Loop(acc);
        }
        seen[i] = true;
        match program[i] {
            (Op::Acc, v) => {
                acc += v;
                pc += 1;
            }
            (Op::Jmp, v) => pc += v,
            (Op::Nop, _) => pc += 1,
        }
    }
}

/// Part A: accumulator immediately before an instruction runs a second time.
fn part_a(program: &[(Op, i64)]) -> i64 {
    match run(program) {
        Halt::Loop(acc) => acc,
        Halt::Ended(_) => panic!("program ended without looping"),
    }
}

/// Part B: flip exactly one nop<->jmp so the program terminates; accumulator at end.
fn part_b(program: &[(Op, i64)]) -> i64 {
    for i in 0..program.len() {
        let flipped = match program[i].0 {
            Op::Nop => Some((Op::Jmp, program[i].1)),
            Op::Jmp => Some((Op::Nop, program[i].1)),
            Op::Acc => None,
        };
        if let Some(op) = flipped {
            let mut candidate = program.to_vec();
            candidate[i] = op;
            if let Halt::Ended(acc) = run(&candidate) {
                return acc;
            }
        }
    }
    panic!("no single flip terminates the program");
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let program = parse(&input);
    println!("Part A (accumulator before second execution) : {}", part_a(&program));
    println!("Part B (accumulator after terminating flip) : {}", part_b(&program));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
nop +0
acc +1
jmp +4
acc +3
jmp -3
acc -99
acc +1
jmp -4
acc +6
";

    #[test]
    fn part_a_example() {
        assert_eq!(part_a(&parse(EXAMPLE)), 5);
    }

    #[test]
    fn part_b_example() {
        // Statement: flipping the jmp +4 (line 3) to nop makes it end with acc 8.
        assert_eq!(part_b(&parse(EXAMPLE)), 8);
    }
}