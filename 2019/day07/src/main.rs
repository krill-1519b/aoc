use std::fs;

fn param_mode(instr: i64, k: usize) -> i64 {
    (instr / 10i64.pow(3 + k as u32 - 1)) % 10
}

fn param_value(prog: &[i64], ip: usize, k: usize) -> i64 {
    let raw = prog[ip + 1 + k];
    if param_mode(prog[ip], k) == 1 {
        raw
    } else {
        prog[raw as usize]
    }
}

/// Run one amplifier copy fed by `inputs` (each opcode-3 consumes the next);
/// returns everything opcode 4 emitted before halt.
fn run_amp(prog_src: &str, inputs: &[i64]) -> Vec<i64> {
    let mut prog: Vec<i64> = prog_src
        .trim()
        .split(',')
        .map(|s| s.trim().parse().expect("intcode value"))
        .collect();
    let mut ip = 0usize;
    let mut next_in = 0usize;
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
                let inp = *inputs.get(next_in).expect("amplifier ran out of inputs");
                next_in += 1;
                let dest = prog[ip + 1] as usize;
                prog[dest] = inp;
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
            99 => return out,
            other => panic!("unknown opcode {other} at ip {ip}"),
        }
    }
}

/// Chain five amplifiers with the given phase settings; signal starts at 0.
fn thruster_signal(prog_src: &str, phases: [i64; 5]) -> i64 {
    let mut signal = 0i64;
    for phase in phases {
        let out = run_amp(prog_src, &[phase, signal]);
        signal = *out.last().expect("amplifier produced no output");
    }
    signal
}

/// Highest thruster signal over every phase-setting permutation of 0..=4.
fn max_thrust(prog_src: &str) -> i64 {
    let phases = [0, 1, 2, 3, 4];
    let mut best = i64::MIN;
    fn rec(prog: &str, remaining: &mut [i64], current: &mut [i64; 5], depth: usize, best: &mut i64) {
        if depth == 5 {
            *best = (*best).max(thruster_signal(prog, *current));
            return;
        }
        for i in depth..remaining.len() {
            remaining.swap(depth, i);
            current[depth] = remaining[depth];
            rec(prog, remaining, current, depth + 1, best);
            remaining.swap(depth, i);
        }
    }
    let mut rem = phases;
    let mut cur = [0; 5];
    rec(prog_src, &mut rem, &mut cur, 0, &mut best);
    best
}

/// A persistent Intcode amplifier that can be fed inputs across calls.
struct Amp {
    prog: Vec<i64>,
    ip: usize,
    halted: bool,
}

impl Amp {
    fn new(prog_src: &str) -> Self {
        Amp {
            prog: prog_src
                .trim()
                .split(',')
                .map(|s| s.trim().parse().expect("intcode value"))
                .collect(),
            ip: 0,
            halted: false,
        }
    }

    /// Consume `input` at the next opcode-3, then run until the machine
    /// needs input again or halts; returns every output produced meanwhile.
    fn feed(&mut self, input: i64) -> (Vec<i64>, bool) {
        let mut pending = Some(input);
        let mut out = Vec::new();
        while !self.halted {
            let instr = self.prog[self.ip];
            let op = instr % 100;
            match op {
                1 => {
                    let (a, b) = (param_value(&self.prog, self.ip, 0), param_value(&self.prog, self.ip, 1));
                    let dest = self.prog[self.ip + 3] as usize;
                    self.prog[dest] = a + b;
                    self.ip += 4;
                }
                2 => {
                    let (a, b) = (param_value(&self.prog, self.ip, 0), param_value(&self.prog, self.ip, 1));
                    let dest = self.prog[self.ip + 3] as usize;
                    self.prog[dest] = a * b;
                    self.ip += 4;
                }
                3 => {
                    match pending.take() {
                        Some(v) => {
                            let dest = self.prog[self.ip + 1] as usize;
                            self.prog[dest] = v;
                            self.ip += 2;
                        }
                        None => return (out, false), // waiting for signal
                    }
                }
                4 => {
                    out.push(param_value(&self.prog, self.ip, 0));
                    self.ip += 2;
                }
                5 => {
                    let (cond, target) = (param_value(&self.prog, self.ip, 0), param_value(&self.prog, self.ip, 1));
                    self.ip = if cond != 0 { target as usize } else { self.ip + 3 };
                }
                6 => {
                    let (cond, target) = (param_value(&self.prog, self.ip, 0), param_value(&self.prog, self.ip, 1));
                    self.ip = if cond == 0 { target as usize } else { self.ip + 3 };
                }
                7 => {
                    let (a, b) = (param_value(&self.prog, self.ip, 0), param_value(&self.prog, self.ip, 1));
                    let dest = self.prog[self.ip + 3] as usize;
                    self.prog[dest] = i64::from(a < b);
                    self.ip += 4;
                }
                8 => {
                    let (a, b) = (param_value(&self.prog, self.ip, 0), param_value(&self.prog, self.ip, 1));
                    let dest = self.prog[self.ip + 3] as usize;
                    self.prog[dest] = i64::from(a == b);
                    self.ip += 4;
                }
                99 => {
                    self.halted = true;
                    return (out, true);
                }
                other => panic!("unknown opcode {other}"),
            }
        }
        (out, true)
    }
}

/// Feedback-loop thruster signal for one phase assignment (phases 5..=9):
/// 0 goes to amp A once; outputs circulate until an amplifier halts; the
/// last output seen is the thruster signal.
fn feedback_signal(prog_src: &str, phases: [i64; 5]) -> i64 {
    let mut amps: Vec<Amp> = phases.iter().map(|p| Amp::new(prog_src)).collect();
    for (amp, phase) in amps.iter_mut().zip(phases) {
        let (_, halted) = amp.feed(phase);
        assert!(!halted, "amplifier halted on its phase setting");
    }
    let mut idx = 0usize;
    let mut signal = 0i64;
    // Keep cycling the not-yet-halted amplifiers until all have finished;
    // the thruster signal is amplifier E's (index 4) last output.
    let mut last_by_amp: Vec<Option<i64>> = vec![None; 5];
    let mut active = 5usize;
    while active > 0 {
        if !amps[idx].halted {
            let (outs, halted) = amps[idx].feed(signal);
            for o in outs {
                last_by_amp[idx] = Some(o);
                signal = o;
            }
            if halted {
                active -= 1;
            }
        }
        idx = (idx + 1) % 5;
    }
    *last_by_amp[4].as_ref().expect("amplifier E produced output")
}

/// Highest feedback-loop signal over permutations of phases 5..=9.
fn max_feedback(prog_src: &str) -> i64 {
    let mut best = i64::MIN;
    fn rec(prog: &str, remaining: &mut [i64], current: &mut [i64; 5], depth: usize, best: &mut i64) {
        if depth == 5 {
            *best = (*best).max(feedback_signal(prog, *current));
            return;
        }
        for i in depth..remaining.len() {
            remaining.swap(depth, i);
            current[depth] = remaining[depth];
            rec(prog, remaining, current, depth + 1, best);
            remaining.swap(depth, i);
        }
    }
    let mut rem = [5, 6, 7, 8, 9];
    let mut cur = [0; 5];
    rec(prog_src, &mut rem, &mut cur, 0, &mut best);
    best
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
    println!("Part A (max thruster signal): {}", max_thrust(&input));
    println!("Part B (feedback max signal): {}", max_feedback(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples() {
        // From the live 2019 Day 7 statement.
        assert_eq!(
            max_thrust("3,15,3,16,1002,16,10,16,1,16,15,15,4,15,99,0,0"),
            43210
        );
        assert_eq!(
            max_thrust("3,23,3,24,1002,24,10,24,1002,23,-1,23,101,5,23,23,1,24,23,23,4,23,99,0,0"),
            54321
        );
        assert_eq!(
            max_thrust("3,31,3,32,1002,32,10,32,1001,31,-2,31,1007,31,0,33,1002,33,7,33,1,33,31,31,1,32,31,31,4,31,99,0,0,0"),
            65210
        );
    }

    #[test]
    fn part_b_statement_examples() {
        // From the live 2019 Day 7 Part Two statement.
        assert_eq!(
            feedback_signal(
                "3,26,1001,26,-4,26,3,27,1002,27,2,27,1,27,26,27,4,27,1001,28,-1,28,1005,28,6,99,0,0,5",
                [9, 8, 7, 6, 5]
            ),
            139629729
        );
        assert_eq!(
            feedback_signal(
                "3,52,1001,52,-5,52,3,53,1,52,56,54,1007,54,5,55,1005,55,26,1001,54,-5,54,1105,1,12,1,53,54,53,1008,54,0,55,1001,55,1,55,2,53,55,53,4,53,1001,56,-1,56,1005,56,6,99,0,0,0,0,10",
                [9, 7, 8, 5, 6]
            ),
            18216
        );
    }
}