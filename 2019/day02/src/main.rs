use std::fs;

fn parse_program(input: &str) -> Vec<i64> {
    input
        .trim()
        .split(',')
        .map(|s| s.trim().parse().expect("intcode value"))
        .collect()
}

/// Run an Intcode program to completion; returns the final memory state.
fn run(mut prog: Vec<i64>) -> Vec<i64> {
    let mut ip = 0;
    loop {
        match prog[ip] {
            1 => {
                let (a, b, o) = (prog[ip + 1] as usize, prog[ip + 2] as usize, prog[ip + 3] as usize);
                prog[o] = prog[a] + prog[b];
                ip += 4;
            }
            2 => {
                let (a, b, o) = (prog[ip + 1] as usize, prog[ip + 2] as usize, prog[ip + 3] as usize);
                prog[o] = prog[a] * prog[b];
                ip += 4;
            }
            99 => return prog,
            other => panic!("unknown opcode {other} at {ip}"),
        }
    }
}

fn gravity_assist(input: &str) -> i64 {
    let mut prog = parse_program(input);
    prog[1] = 12;
    prog[2] = 2;
    run(prog)[0]
}

/// Search noun/verb pairs in 0..=99 for one whose run halts with `target`
/// at address 0; memory is reset from the program for every attempt.
fn find_noun_verb(input: &str, target: i64) -> Option<(i64, i64)> {
    let base = parse_program(input);
    for noun in 0..=99 {
        for verb in 0..=99 {
            let mut prog = base.clone();
            prog[1] = noun;
            prog[2] = verb;
            if run(prog)[0] == target {
                return Some((noun, verb));
            }
        }
    }
    None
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
    println!("Part A (position 0 after 1202 alarm): {}", gravity_assist(&input));
    let (noun, verb) = find_noun_verb(&input, 19690720).expect("noun/verb pair");
    println!("Part B (100 * noun + verb, noun={noun}, verb={verb}): {}", 100 * noun + verb);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples() {
        // From the live 2019 Day 2 statement (plain runs, no 12/2 preamble).
        assert_eq!(
            run(parse_program("1,9,10,3,2,3,11,0,99,30,40,50")),
            vec![3500, 9, 10, 70, 2, 3, 11, 0, 99, 30, 40, 50]
        );
        assert_eq!(run(parse_program("1,0,0,0,99")), vec![2, 0, 0, 0, 99]);
        assert_eq!(run(parse_program("2,3,0,3,99")), vec![2, 3, 0, 6, 99]);
        assert_eq!(run(parse_program("2,4,4,5,99,0")), vec![2, 4, 4, 5, 99, 9801]);
        // Runs two opcodes: 1+1 -> pos 4, then 5*6 -> pos 0, then halt.
        assert_eq!(run(parse_program("1,1,1,4,99,5,6,0,99")), vec![30, 1, 1, 4, 2, 5, 6, 0, 99]);
    }
}