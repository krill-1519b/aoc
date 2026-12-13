use std::fs;

/// Intcode computer with position/immediate/relative parameter modes,
/// opcode 9 (relative base offset), and zero-filled memory that grows
/// on demand beyond the initial program. Inputs arrive dynamically via
/// `feed`; outputs accumulate in `out` for the driver to drain.
struct Cpu {
    mem: Vec<i64>,
    ip: usize,
    rb: i64,
    inputs: std::collections::VecDeque<i64>,
    out: Vec<i64>,
}

impl Cpu {
    fn new(prog_in: &str) -> Self {
        let mem: Vec<i64> = prog_in
            .trim()
            .split(',')
            .map(|s| s.trim().parse().expect("intcode value"))
            .collect();
        Cpu { mem, ip: 0, rb: 0, inputs: std::collections::VecDeque::new(), out: Vec::new() }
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
        self.inputs.pop_front().expect("program asked for more input")
    }

    fn feed(&mut self, v: i64) {
        self.inputs.push_back(v);
    }

    /// True when the instruction at ip is opcode 3 (will consume an input).
    fn wants_input(&mut self) -> bool {
        self.read(self.ip as i64) % 100 == 3
    }

    /// Remove and return the oldest buffered output, if any.
    fn drain_out(&mut self) -> Option<i64> {
        if self.out.is_empty() {
            None
        } else {
            Some(self.out.remove(0))
        }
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
}

// ---------------------------------------------------------------------------
// Day 25 (finale, single part): the droid game on Santa's ship. The statement
// carries no worked examples — the puzzle IS the interactive Intcode program.
//
// Ship layout discovered by exhaustive exploration (19 rooms); the only
// obstacle is the pressure-sensitive floor south of the Security Checkpoint,
// which admits a droid whose carried weight matches the ship's standard. Four
// items hit that weight exactly: space heater, pointer, wreath, dehydrated
// water. Three other items are traps and must NOT be taken: the escape pod
// (launches the droid into space), the photons (summon a Grue), and the giant
// electromagnet (immobilizes whoever carries it).
//
// Driving notes learned the hard way:
//  - The game consumes each command BYTE-BY-BYTE, so the pump must keep
//    stepping while an opcode-3 input is pending as long as input bytes are
//    queued; it may only idle at a fresh prompt (pending opcode 3 AND empty
//    input queue).
//  - Room displays always start with a `== Title ==` line; refusals never do.
//  - Entering the pressure floor while underweight/overweight prints the
//    floor's analysis AND the ejection recovery room — physical position is
//    the LAST titled room, not the first.

/// Every `== Title ==` header line of a response, in order.
fn headers(resp: &str) -> Vec<String> {
    resp.lines()
        .filter_map(|l| l.strip_prefix("== ").and_then(|r| r.strip_suffix(" ==")))
        .map(str::to_string)
        .collect()
}

/// Pull the airlock code out of Santa's radio message:
/// "...typing 196872 on the keypad at the main airlock."
fn password_from(resp: &str) -> Option<String> {
    let at = resp.find("typing ")? + "typing ".len();
    let digits: String = resp[at..].chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

struct Game {
    cpu: Cpu,
    log: String,
}

impl Game {
    fn new(prog: &str) -> Self {
        Game { cpu: Cpu::new(prog), log: String::new() }
    }

    /// Step until the program waits for a FRESH command (opcode 3 pending and
    /// input queue drained), returning every character produced in between.
    fn pump(&mut self) -> String {
        let mut s = String::new();
        let mut guard = 0u64;
        loop {
            guard += 1;
            assert!(guard < 50_000_000, "pump ran away");
            if !self.cpu.step() {
                break;
            }
            while let Some(v) = self.cpu.drain_out() {
                s.push(v as u8 as char);
            }
            if self.cpu.wants_input() && self.cpu.inputs.is_empty() {
                break;
            }
        }
        while let Some(v) = self.cpu.drain_out() {
            s.push(v as u8 as char);
        }
        s
    }

    /// Send one newline-terminated command; returns the full response.
    fn send(&mut self, cmd: &str) -> String {
        for b in cmd.bytes() {
            self.cpu.feed(b as i64);
        }
        self.cpu.feed(b'\n' as i64);
        let s = self.pump();
        self.log.push_str(&format!("\n----- >>> {cmd}\n{s}"));
        s
    }
}

/// What a scripted step must produce, checked against the live game.
enum Expect {
    /// Last `== Title ==` header of the response equals this room.
    Room(&'static str),
    /// The droid picks up this item.
    Take(&'static str),
    /// The pressure floor accepts the current weight: passage confirmed.
    Through,
}

/// Verified walking route from the Hull Breach to the cockpit, carrying
/// exactly the four weight-matching items. Every move is asserted against the
/// room it lands in, so any drift in the program shows up immediately.
const ROUTE: &[(&str, Expect)] = &[
    ("east", Expect::Room("Kitchen")),
    ("south", Expect::Room("Sick Bay")),
    ("south", Expect::Room("Crew Quarters")),
    ("take space heater", Expect::Take("space heater")),
    ("north", Expect::Room("Sick Bay")),
    ("north", Expect::Room("Kitchen")),
    ("west", Expect::Room("Hull Breach")),
    ("west", Expect::Room("Arcade")),
    ("south", Expect::Room("Storage")),
    ("take pointer", Expect::Take("pointer")),
    ("south", Expect::Room("Hot Chocolate Fountain")),
    ("north", Expect::Room("Storage")),
    ("north", Expect::Room("Arcade")),
    ("east", Expect::Room("Hull Breach")),
    ("east", Expect::Room("Kitchen")),
    ("north", Expect::Room("Gift Wrapping Center")),
    ("take wreath", Expect::Take("wreath")),
    ("north", Expect::Room("Observatory")),
    ("west", Expect::Room("Hallway")),
    ("take dehydrated water", Expect::Take("dehydrated water")),
    ("north", Expect::Room("Warp Drive Maintenance")),
    ("east", Expect::Room("Security Checkpoint")),
    ("south", Expect::Through),
];

/// Walk the ship and return the main-airlock password.
fn solve(prog: &str) -> String {
    let mut g = Game::new(prog);
    let boot = g.pump();
    g.log.push_str(&format!("\n----- BOOT\n{boot}"));
    assert_eq!(headers(&boot).last().map(String::as_str), Some("Hull Breach"), "unexpected start room");
    let mut final_resp = String::new();
    for (cmd, expect) in ROUTE {
        let resp = g.send(cmd);
        match expect {
            Expect::Room(title) => assert_eq!(
                headers(&resp).last().map(String::as_str),
                Some(*title),
                "after {cmd:?}, landed in {:?} instead of {title:?}",
                headers(&resp).last()
            ),
            Expect::Take(item) => assert!(
                resp.contains(&format!("You take the {item}.")),
                "after {cmd:?}, expected to take {item:?}: {resp}"
            ),
            Expect::Through => {
                assert!(resp.contains("Analysis complete! You may proceed."), "gate rejected: {resp}");
                assert!(resp.contains("cockpit"), "expected to reach the cockpit: {resp}");
            }
        }
        final_resp = resp;
    }
    password_from(&final_resp).expect("Santa's radio message names the airlock code")
}

fn load_input() -> String {
    for base in [std::env::current_dir().unwrap(), std::path::Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()] {
        let p = base.join("input.txt");
        if p.is_file() {
            return fs::read_to_string(p).expect("read input.txt");
        }
    }
    panic!("input.txt not found (cwd or manifest dir)");
}

fn main() {
    let prog = load_input();
    // Part Two is not a puzzle: once both airlock facts are known, the day's
    // level-2 form is a pre-filled claim button ([Align the Warp Drive],
    // answer=0) which awards the fiftieth star. Nothing to compute here.
    println!("Part A (main airlock password): {}", solve(&prog));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_to_halt(cpu: &mut Cpu) -> Vec<i64> {
        let mut guard = 0;
        while cpu.step() {
            guard += 1;
            assert!(guard < 10_000_000);
        }
        let mut v = Vec::new();
        while let Some(x) = cpu.drain_out() {
            v.push(x);
        }
        v
    }

    #[test]
    fn cpu_quine_echoes_program() {
        let q = "109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99";
        let want: Vec<i64> = q.split(',').map(|s| s.parse().unwrap()).collect();
        let mut c = Cpu::new(q);
        assert_eq!(run_to_halt(&mut c), want);
    }

    #[test]
    fn cpu_relative_mode_echoes_input() {
        // rb=2; store input at rb+0 (=addr 2); print addr 2 -> echoes input.
        let mut c = Cpu::new("109,2,203,0,4,2,99");
        c.feed(7);
        assert_eq!(run_to_halt(&mut c), vec![7]);
    }

    /// Fixture captured verbatim from the served program's gate-pass response.
    const RADIO: &str = "\n\n\n== Pressure-Sensitive Floor ==\nAnalyzing...\n\nDoors here lead:\n- north\n\nA loud, robotic voice says \"Analysis complete! You may proceed.\" and you enter the cockpit.\nSanta notices your small droid, looks puzzled for a moment, realizes what has happened, and radios your ship directly.\n\"Oh, hello! You should be able to get in by typing 196872 on the keypad at the main airlock.\"";

    #[test]
    fn password_extraction() {
        assert_eq!(password_from(RADIO).as_deref(), Some("196872"));
        assert_eq!(password_from("no code here"), None);
        assert_eq!(password_from("typing abc on the keypad"), None);
    }

    #[test]
    fn headers_and_ejection_landing() {
        // An ejection response names both rooms; physical landing is the last.
        let ejected = "== Pressure-Sensitive Floor ==\nAlert!\n\n== Security Checkpoint ==\ndoors...";
        assert_eq!(headers(ejected), vec!["Pressure-Sensitive Floor".to_string(), "Security Checkpoint".to_string()]);
        assert_eq!(headers("You can't go that way."), Vec::<String>::new());
    }

    /// End-to-end anchor: the served input's own game yields the same code
    /// our probes extracted (regression guard, mirrors prior-year solvers).
    #[test]
    fn real_input_solves() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let prog = fs::read_to_string(path).expect("reads served input");
        assert_eq!(solve(&prog), "196872");
    }
}