use std::collections::VecDeque;
use std::fs;

/// Intcode computer with position/immediate/relative parameter modes,
/// opcode 9 (relative base offset), and zero-filled memory that grows
/// on demand beyond the initial program. Inputs arrive dynamically via
/// `feed` (VecDeque); outputs accumulate in `out` for the driver to drain.
struct Cpu {
    mem: Vec<i64>,
    ip: usize,
    rb: i64,
    inputs: std::collections::VecDeque<i64>,
    out: Vec<i64>,
    last_instr: i64,
}

impl Cpu {
    fn new(prog_in: &str) -> Self {
        let mem: Vec<i64> = prog_in
            .trim()
            .split(',')
            .map(|s| s.trim().parse().expect("intcode value"))
            .collect();
        Cpu { mem, ip: 0, rb: 0, inputs: std::collections::VecDeque::new(), out: Vec::new(), last_instr: -1 }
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
        self.last_instr = instr;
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
struct Nic {
    cpu: Cpu,
    triple: [i64; 3],
    tcount: usize,
    /// Y of a packet whose X was fed but whose Y the program hasn't read yet.
    pending_y: Option<i64>,
    /// True when the previous feed was the X half of a starved (-1) receive;
    /// the statement pairs each receive with one follow-up input instruction,
    /// so the matching Y half must also be -1 even if a packet just arrived.
    starved: bool,
    halted: bool,
}

/// Run the network round-robin: each computer gets a turn and executes until
/// it emits a complete packet, consumes/requests an input, or halts; packets
/// destined below `progs.len()` are queued for the recipient, anything else
/// goes to `external(dest, x, y)`, which returns true to stop the whole
/// simulation. With `nat_hold`, packets to address 255 are absorbed by a NAT
/// that remembers only the last one; when a round completes with no packet
/// emitted anywhere, no packet delivered to any computer, and every receive
/// queue empty (the statement's idle condition), the transition into that
/// quiet state makes the NAT send its held packet to address 0 via
/// `external(0, x, y)` without clearing it, so a later idle period can relay
/// the same packet again. Returns once `external` stops it or every computer
/// has halted. Idle computers keep being polled with -1 reads (the statement's
/// idle behavior), so this runs forever on a live NIC network — callers must
/// stop it via `external`. A generous round cap guards against runaway loops;
/// hitting it prints a diagnostic and returns.
///
/// Contract: each computer is pre-fed its boot address as its first input
/// value, so programs must consume it before any other input (the real NIC
/// does — "it will request its network address via a single input
/// instruction" at boot).
fn pump<F>(progs: &[String], external: &mut F, nat_hold: bool) -> (u64, u64)
where
    F: FnMut(usize, i64, i64) -> bool,
{
    const DEFAULT_ROUND_CAP: u64 = 50_000_000;
    let round_cap = std::env::var("AOC23_CAP").ok().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_ROUND_CAP);
    let n = progs.len();
    let mut nics: Vec<Nic> = progs
        .iter()
        .enumerate()
        .map(|(i, prog)| {
            let mut nic = Nic { cpu: Cpu::new(prog), triple: [0; 3], tcount: 0, pending_y: None, starved: false, halted: false };
            nic.cpu.feed(i as i64); // boot: each computer requests its address
            nic
        })
        .collect();
    let mut queues: Vec<VecDeque<(i64, i64)>> = (0..n).map(|_| VecDeque::new()).collect();
    let mut packets = 0u64;
    let mut rounds = 0u64;
    let mut nat_last: Option<(i64, i64)> = None;
    let mut prev_quiet = false;

    'rounds: loop {
        rounds += 1;
        if rounds > round_cap {
            eprintln!("round cap reached after {packets} packets");
            break 'rounds;
        }
        let mut all_halted = true;
        let mut emitted = false;
        // Real packet delivery activity (as opposed to idle -1 polling): a
        // computer taking a queued packet or completing a half-read one.
        let mut delivered = false;
        for i in 0..n {
            let nic = &mut nics[i];
            if nic.halted {
                continue;
            }
            all_halted = false;
            loop {
                if !nic.cpu.step() {
                    nic.halted = true;
                    break;
                }
                while let Some(v) = nic.cpu.drain_out() {
                    if std::env::var_os("AOC23_TRACE").is_some() && i < 2 {
                        eprintln!("out #{}.{t} from {i}: {v}", packets, t = nic.tcount);
                    }
                    nic.triple[nic.tcount] = v;
                    nic.tcount += 1;
                    if nic.tcount == 3 {
                        let (dest, x, y) = (nic.triple[0], nic.triple[1], nic.triple[2]);
                        nic.tcount = 0;
                        packets += 1;
                        if std::env::var_os("AOC23_TRACE").is_some() {
                            eprintln!("r{rounds} pkt #{packets} from {i}: ({dest}, {x}, {y})");
                        }
                        emitted = true;
                        if nat_hold && dest == 255 {
                            nat_last = Some((x, y));
                        } else if (dest as usize) < n {
                            queues[dest as usize].push_back((x, y));
                        } else if external(dest as usize, x, y) {
                            return (packets, rounds);
                        }
                    }
                }
                if nic.cpu.wants_input() {
                    // One fed value per input event; receives are atomic
                    // pairs per the statement: finish a half-read packet,
                    // complete a starved (-1, -1) receive, start the next
                    // queued packet, or deliver a fresh -1. The fed value is
                    // consumed when this computer gets its next turn.
                    if let Some(y) = nic.pending_y.take() {
                        delivered = true;
                        if std::env::var_os("AOC23_TRACE").is_some() {
                            eprintln!("r{rounds} feed-Y to {i}: {y}");
                        }
                        nic.cpu.feed(y);
                    } else if nic.starved {
                        nic.starved = false;
                        if std::env::var_os("AOC23_TRACE").is_some() {
                            eprintln!("r{rounds} feed-starved -1 to {i}");
                        }
                        nic.cpu.feed(-1);
                    } else if let Some((x, y)) = queues[i].pop_front() {
                        delivered = true;
                        if std::env::var_os("AOC23_TRACE").is_some() {
                            eprintln!("r{rounds} deq by {i}: ({x}, {y})");
                        }
                        nic.cpu.feed(x);
                        nic.pending_y = Some(y);
                    } else {
                        nic.starved = true;
                        nic.cpu.feed(-1);
                    }
                    break; // one input event per turn, then yield
                }
            }
        }
        if all_halted {
            break 'rounds;
        }
        // A round is quiet when nobody emitted, no packet was delivered to
        // any computer (real receives count as activity; idle -1 polling
        // does not), and every receive queue is empty. The network is idle
        // per the statement when it goes quiet, and on that transition the
        // NAT sends its held packet to address 0. The held packet is kept,
        // not cleared, so a later idle period can relay the same one again.
        let quiet = !emitted && !delivered && queues.iter().all(|q| q.is_empty());
        if nat_hold && quiet && !prev_quiet {
            if let Some((x, y)) = nat_last {
                if std::env::var_os("AOC23_TRACE").is_some() {
                    eprintln!("NAT idle-relay at round {rounds}: ({x}, {y}) -> 0");
                }
                queues[0].push_back((x, y));
                if external(0, x, y) {
                    return (packets, rounds);
                }
            }
        }
        prev_quiet = quiet;
    }
    if std::env::var_os("AOC23_DUMP").is_some() {
        for (i, nic) in nics.iter().enumerate() {
            let cells: Vec<String> = (nic.cpu.ip..nic.cpu.ip + 8)
                .map(|a| nic.cpu.mem.get(a).map_or("·".to_string(), |v| v.to_string()))
                .collect();
            eprintln!(
                "nic {i}: halted={} ip={} rb={} last_instr={} queued_inputs={} queue={} tcount={} pending_y={:?} starved={} mem@ip=[{}]",
                nic.halted,
                nic.cpu.ip,
                nic.cpu.rb,
                nic.cpu.last_instr,
                nic.cpu.inputs.len(),
                queues[i].len(),
                nic.tcount,
                nic.pending_y,
                nic.starved,
                cells.join(",")
            );
        }
    }
    (packets, rounds)
}

fn part_a(prog: &str) -> Option<i64> {
    let progs = vec![prog.to_string(); 50];
    let mut answer = None;
    let (packets, rounds) = pump(&progs, &mut |dest, _x, y| {
        assert_eq!(dest, 255, "unexpected external destination {dest}");
        answer = Some(y);
        true // first packet to the NAT ends Part A
    }, false);
    if answer.is_none() {
        eprintln!("no NAT packet: {packets} packets over {rounds} rounds");
    }
    answer
}

fn part_b(prog: &str) -> Option<i64> {
    let progs = vec![prog.to_string(); 50];
    let mut answer = None;
    let mut prev_y: Option<i64> = None;
    let (packets, rounds) = pump(&progs, &mut |dest, _x, y| {
        assert_eq!(dest, 0, "unexpected NAT release destination {dest}");
        if prev_y == Some(y) {
            answer = Some(y);
            return true; // first Y delivered to address 0 twice in a row
        }
        prev_y = Some(y);
        false
    }, true);
    if answer.is_none() {
        eprintln!("no repeated NAT delivery: {packets} packets over {rounds} rounds");
    }
    answer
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
    match part_a(&prog) {
        Some(y) => println!("Part A (first Y sent to address 255): {y}"),
        None => println!("Part A: no NAT packet found"),
    }
    match part_b(&prog) {
        Some(y) => println!("Part B (first Y delivered to address 0 twice in a row): {y}"),
        None => println!("Part B: no repeated NAT delivery found"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Diagnostic (run with --nocapture): step-trace one computer booting the
    /// real NIC program to see its actual control flow.
    #[test]
    fn trace_real_program_boot() {
        let prog = load_input();
        let mut cpu = Cpu::new(&prog);
        cpu.feed(7);
        for i in 0..400 {
            let ip = cpu.ip;
            let instr = cpu.read(ip as i64);
            eprintln!("step {i}: ip={ip} instr={instr}");
            if !cpu.step() {
                eprintln!("halted");
                break;
            }
            while let Some(v) = cpu.drain_out() {
                eprintln!("  out: {v}");
            }
            if cpu.wants_input() {
                eprintln!("  wants input at ip={}", cpu.ip);
                cpu.feed(-1);
            }
        }
    }

    /// One computer emits (dest 9, X = its boot address, Y = -7) and halts.
    #[test]
    fn toy_boot_address_and_triple_routing() {
        let progs = vec!["3,100,104,9,4,100,104,-7,99".to_string(), "99".to_string()];
        let mut seen: Vec<(usize, i64, i64)> = Vec::new();
        pump(&progs, &mut |dest, x, y| {
            seen.push((dest, x, y));
            false
        }, false);
        assert_eq!(seen, vec![(9, 0, -7)]);
    }

    /// Self-queued packets arrive FIFO across two input events. The first
    /// instruction consumes the boot address (see pump contract).
    #[test]
    fn toy_self_packets_fifo() {
        // Read boot addr, send (self, 11, 22) then (self, 33, 44), then read
        // both pairs back and report each externally as (dest 9, X, Y).
        let prog = "3,199,104,0,104,11,104,22,104,0,104,33,104,44,3,100,3,101,104,9,4,100,4,101,3,102,3,103,104,9,4,102,4,103,99";
        let mut seen: Vec<(usize, i64, i64)> = Vec::new();
        pump(&[prog.to_string()], &mut |_from, x, y| {
            seen.push((0, x, y));
            false
        }, false);
        assert_eq!(seen, vec![(0, 11, 22), (0, 33, 44)]);
    }

    /// An empty receive queue yields -1 per the statement (after the boot
    /// address has been consumed).
    #[test]
    fn toy_empty_queue_yields_minus_one() {
        let prog = "3,199,3,100,104,9,4,100,4,100,99";
        let mut seen: Vec<(usize, i64, i64)> = Vec::new();
        pump(&[prog.to_string()], &mut |_from, x, y| {
            seen.push((0, x, y));
            false
        }, false);
        assert_eq!(seen, vec![(0, -1, -1)]);
    }

    /// With nat_hold, a packet to 255 is absorbed; once the network goes idle
    /// the NAT relays its held packet to address 0, and a later idle period
    /// relays the same packet again (the held packet is not cleared).
    #[test]
    fn toy_nat_idle_relay_repeats() {
        // Boot addr; send (255, 5, 77); then poll forever with single reads.
        let prog = "3,199,104,255,104,5,104,77,3,199,1105,1,8".to_string();
        let mut seen: Vec<i64> = Vec::new();
        pump(
            &[prog.to_string()],
            &mut |_dest, _x, y| {
                seen.push(y);
                seen.len() >= 2 // stop after the repeat
            },
            true,
        );
        assert_eq!(seen, vec![77, 77]);
    }
}