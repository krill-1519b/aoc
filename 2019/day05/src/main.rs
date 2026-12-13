use std::fs;

/// Parameter mode (0 position, 1 immediate) of the k-th parameter (0-based)
/// of an instruction word.
fn param_mode(instr: i64, k: usize) -> i64 {
    (instr / 10i64.pow(3 + k as u32 - 1)) % 10
}

/// Fetch the value of parameter k (0-based) of the instruction at `ip`,
/// honoring its mode; position mode dereferences through memory.
fn param_value(prog: &[i64], ip: usize, k: usize) -> i64 {
    let raw = prog[ip + 1 + k];
    if param_mode(prog[ip], k) == 1 {
        raw
    } else {
        prog[raw as usize]
    }
}

/// Run an Intcode program (opcodes 1-8, 99) feeding `input` to opcode 3;
/// returns (outputs, final memory).
fn run(prog_in: &str, input: i64) -> (Vec<i64>, Vec<i64>) {
    let mut prog: Vec<i64> = prog_in
        .trim()
        .split(',')
        .map(|s| s.trim().parse().expect("intcode value"))
        .collect();
    let mut ip = 0usize;
    let mut out = Vec::new();
    loop {
        let instr = prog[ip];
        let op = instr % 100;
        match op {
            1 => {
                let (a, b) = (param_value(&prog, ip, 0), param_value(&prog, ip, 1));
                let dest = prog[ip + 3] as usize;
                prog[dest] = a + b;
                ip += 4;
            }
            2 => {
                let (a, b) = (param_value(&prog, ip, 0), param_value(&prog, ip, 1));
                let dest = prog[ip + 3] as usize;
                prog[dest] = a * b;
                ip += 4;
            }
            3 => {
                let dest = prog[ip + 1] as usize;
                prog[dest] = input;
                ip += 2;
            }
            4 => {
                out.push(param_value(&prog, ip, 0));
                ip += 2;
            }
            5 => {
                let (cond, target) = (param_value(&prog, ip, 0), param_value(&prog, ip, 1));
                ip = if cond != 0 { target as usize } else { ip + 3 };
            }
            6 => {
                let (cond, target) = (param_value(&prog, ip, 0), param_value(&prog, ip, 1));
                ip = if cond == 0 { target as usize } else { ip + 3 };
            }
            7 => {
                let (a, b) = (param_value(&prog, ip, 0), param_value(&prog, ip, 1));
                let dest = prog[ip + 3] as usize;
                prog[dest] = i64::from(a < b);
                ip += 4;
            }
            8 => {
                let (a, b) = (param_value(&prog, ip, 0), param_value(&prog, ip, 1));
                let dest = prog[ip + 3] as usize;
                prog[dest] = i64::from(a == b);
                ip += 4;
            }
            99 => return (out, prog),
            other => panic!("unknown opcode {other} at ip {ip}"),
        }
    }
}

fn diagnostics(input: &str) -> i64 {
    let (out, _) = run(input, 1);
    *out.last().expect("at least one output")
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
    println!("Part A (diagnostic code): {}", diagnostics(&input));
    let (out, _) = run(&input, 5);
    println!(
        "Part B (diagnostic code, system ID 5): {}",
        out.last().expect("at least one output")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples() {
        // Echo program from the statement: 3,0,4,0,99 outputs its input.
        assert_eq!(run("3,0,4,0,99", 7).0, vec![7]);
        // Parameter-mode multiply walk-through: 1002,4,3,4,33 -> 33*3 at pos 4.
        let (_, mem) = run("1002,4,3,4,33", 0);
        assert_eq!(mem[4], 99);
        // Negative immediates: 1101,100,-1 -> 99 stored at position 4.
        let (_, mem) = run("1101,100,-1,4,99", 0);
        assert_eq!(mem[4], 99);
    }

    #[test]
    fn part_two_statement_example() {
        // Larger example from the live Day 5 Part Two statement: outputs
        // 999 below 8, 1000 equal to 8, 1001 above 8.
        let prog = "3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,\n1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,\n999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99";
        assert_eq!(run(prog, 7).0, vec![999]);
        assert_eq!(run(prog, 8).0, vec![1000]);
        assert_eq!(run(prog, 9).0, vec![1001]);
    }
}