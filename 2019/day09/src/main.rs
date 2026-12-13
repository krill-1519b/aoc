use std::fs;

/// Intcode computer with position/immediate/relative parameter modes,
/// opcode 9 (relative base offset), and zero-filled memory that grows
/// on demand beyond the initial program.
struct Cpu {
    mem: Vec<i64>,
    ip: usize,
    rb: i64,
    inputs: Vec<i64>,
    in_pos: usize,
    out: Vec<i64>,
}

impl Cpu {
    fn new(prog_in: &str, inputs: &[i64]) -> Self {
        let mem: Vec<i64> = prog_in
            .trim()
            .split(',')
            .map(|s| s.trim().parse().expect("intcode value"))
            .collect();
        Cpu { mem, ip: 0, rb: 0, inputs: inputs.to_vec(), in_pos: 0, out: Vec::new() }
    }

    fn mode(&self, instr: i64, k: usize) -> i64 {
        (instr / 10i64.pow(2 + k as u32)) % 10
    }

    /// Resolve a parameter's raw operand to a memory address per its mode;
    /// negative addresses are invalid per the statement.
    fn addr(&self, raw: i64, mode: i64) -> i64 {
        let a = match mode {
            2 => self.rb + raw,
            _ => raw,
        };
        assert!(a >= 0, "negative memory address {a} at ip {}", self.ip);
        a
    }

    fn read(&mut self, a: i64) -> i64 {
        let a = a as usize;
        if self.mem.len() <= a {
            self.mem.resize(a + 1, 0);
        }
        self.mem[a]
    }

    fn write(&mut self, a: i64, v: i64) {
        let a = a as usize;
        if self.mem.len() <= a {
            self.mem.resize(a + 1, 0);
        }
        self.mem[a] = v;
    }

    /// Value of parameter k honoring its mode (immediate returns the raw
    /// operand; position/relative dereference through memory).
    fn param(&mut self, instr: i64, k: usize) -> i64 {
        let raw = self.read(self.ip as i64 + 1 + k as i64);
        match self.mode(instr, k) {
            1 => raw,
            m => {
                let a = self.addr(raw, m);
                self.read(a)
            }
        }
    }

    /// Address parameter k designates for writing (position or relative).
    fn param_dest(&mut self, instr: i64, k: usize) -> i64 {
        let raw = self.read(self.ip as i64 + 1 + k as i64);
        let m = self.mode(instr, k);
        assert!(m != 1, "immediate mode is not a valid write destination");
        self.addr(raw, m)
    }

    fn next_input(&mut self) -> i64 {
        assert!(self.in_pos < self.inputs.len(), "program asked for more input");
        let v = self.inputs[self.in_pos];
        self.in_pos += 1;
        v
    }

    /// Execute one instruction; false means the program halted (opcode 99).
    fn step(&mut self) -> bool {
        let instr = self.read(self.ip as i64);
        match instr % 100 {
            1 | 2 => {
                let a = self.param(instr, 0);
                let b = self.param(instr, 1);
                let dest = self.param_dest(instr, 2);
                self.write(dest, if instr % 100 == 1 { a + b } else { a * b });
                self.ip += 4;
            }
            3 => {
                let dest = self.param_dest(instr, 0);
                let v = self.next_input();
                self.write(dest, v);
                self.ip += 2;
            }
            4 => {
                let v = self.param(instr, 0);
                self.out.push(v);
                self.ip += 2;
            }
            5 | 6 => {
                let cond = self.param(instr, 0) != 0;
                let target = self.param(instr, 1);
                let taken = (instr % 100 == 5) == cond;
                self.ip = if taken { target as usize } else { self.ip + 3 };
            }
            7 | 8 => {
                let a = self.param(instr, 0);
                let b = self.param(instr, 1);
                let dest = self.param_dest(instr, 2);
                self.write(dest, i64::from(if instr % 100 == 7 { a < b } else { a == b }));
                self.ip += 4;
            }
            9 => {
                let delta = self.param(instr, 0);
                self.rb += delta;
                self.ip += 2;
            }
            99 => return false,
            other => panic!("unknown opcode {other} at ip {}", self.ip),
        }
        true
    }

    fn run(mut self) -> Vec<i64> {
        while self.step() {}
        self.out
    }
}

fn boost_keycode(prog: &str) -> i64 {
    let mut out = Cpu::new(prog, &[1]).run().into_iter();
    let keycode = out.next().expect("at least one output");
    assert!(out.next().is_none(), "BOOST keycode must be the only output");
    keycode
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
    println!("Part A (BOOST keycode): {}", boost_keycode(&input));
    let mut out = Cpu::new(&input, &[2]).run().into_iter();
    let coords = out.next().expect("at least one output");
    assert!(out.next().is_none(), "sensor boost mode outputs exactly one value");
    println!("Part B (distress signal coordinates): {coords}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_examples() {
        // Quine: copies itself to output. Note 204,-1 relies on relative-mode
        // reads (rb was set to 1 by 109,1, so it prints mem[0] = 109).
        let quine = "109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99";
        let expected: Vec<i64> = quine.split(',').map(|s| s.parse().unwrap()).collect();
        assert_eq!(Cpu::new(quine, &[]).run(), expected);
        // 16-digit number (cross-checked with Node BigInt): 34915192^2.
        assert_eq!(Cpu::new("1102,34915192,34915192,7,4,7,99", &[]).run(), vec![1_219_070_632_396_864]);
        // Large immediate.
        assert_eq!(Cpu::new("104,1125899906842624,99", &[]).run(), vec![1_125_899_906_842_624]);
    }

    #[test]
    fn relative_mode_reads_and_writes() {
        // rb=2; store input at rb+0 (=addr 2); print addr 2 -> echoes input.
        assert_eq!(Cpu::new("109,2,203,0,4,2,99", &[7]).run(), vec![7]);
        // rb=5 then -2 -> rb=3; relative read of rb-1 (=addr 2) yields 109.
        assert_eq!(Cpu::new("109,5,109,-2,204,-1,99", &[]).run(), vec![109]);
        // Memory beyond the program is zero and writable via relative mode:
        // rb=1000; write input at rb+0; read it back.
        assert_eq!(Cpu::new("109,1000,203,0,204,0,99", &[42]).run(), vec![42]);
    }
}