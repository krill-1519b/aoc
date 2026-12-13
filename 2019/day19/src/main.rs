use std::collections::VecDeque;
use std::fs;struct Cpu {
    mem: Vec<i64>,
    ip: usize,
    rb: i64,
    inputs: VecDeque<i64>,
    out: Vec<i64>,
}

impl Cpu {
    fn new(prog_in: &str) -> Self {
        let mem: Vec<i64> = prog_in
            .trim()
            .split(',')
            .map(|s| s.trim().parse().expect("intcode value"))
            .collect();
        Cpu { mem, ip: 0, rb: 0, inputs: VecDeque::new(), out: Vec::new() }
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

    /// True when the instruction at ip is opcode 3 (will consume an input).
    fn wants_input(&mut self) -> bool {
        self.read(self.ip as i64) % 100 == 3
    }

    fn feed(&mut self, v: i64) {
        self.inputs.push_back(v);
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
/// Run the drone program once for (X, Y) and return its single report:
/// 0 = stationary, 1 = pulled by the beam.
fn drone_at(program: &str, x: i64, y: i64) -> i64 {
    let mut cpu = Cpu::new(program);
    cpu.feed(x);
    cpu.feed(y);
    loop {
        if !cpu.step() || !cpu.out.is_empty() {
            break;
        }
    }
    *cpu.out.first().expect("drone program halted before reporting")
}

/// Count points affected by the tractor beam in the n×n grid closest to
/// the emitter, with X and Y each spanning 0..n.
fn scan_count(program: &str, n: i64) -> usize {
    (0..n)
        .map(|x| (0..n).filter(|&y| drone_at(program, x, y) == 1).count())
        .sum()
}

/// The contiguous pulled run on row `y` as [first, last] x, or None when
/// the row holds no pulled point. The search starts near the previous
/// row's start (the beam's left edge drifts by about one column per row)
/// and falls back to a full row scan; pulled points beyond an interior
/// gap are deliberately not reported, which is all a containment check
/// needs.
fn row_span(program: &str, y: i64, hint: i64, x_cap: i64) -> Option<(i64, i64)> {
    let mut a = (hint.max(0)..=(hint + 64).min(x_cap))
        .find(|&x| drone_at(program, x, y) == 1);
    if a.is_none() {
        a = (0..=x_cap).find(|&x| drone_at(program, x, y) == 1);
    }
    let mut a = a?;
    // Guard against a left edge that steps backwards: walk to the true start.
    while a > 0 && drone_at(program, a - 1, y) == 1 {
        a -= 1;
    }
    let mut b = a;
    while b + 1 <= x_cap && drone_at(program, b + 1, y) == 1 {
        b += 1;
    }
    if b == x_cap {
        // The run may have been truncated by the cap; make sure it ended.
        assert_eq!(
            drone_at(program, x_cap + 1, y),
            0,
            "row {y}: pulled run reached the x cap {x_cap}"
        );
    }
    Some((a, b))
}

/// Contiguous pulled interval per row for y in 0..=y_cap.
fn compute_spans(program: &str, y_cap: i64) -> Vec<Option<(i64, i64)>> {
    let mut spans = Vec::with_capacity((y_cap + 1) as usize);
    let mut hint = 0i64;
    for y in 0..=y_cap {
        let x_cap = y + 500;
        match row_span(program, y, hint, x_cap) {
            Some(span) => {
                hint = span.0;
                spans.push(Some(span));
            }
            None => spans.push(None),
        }
    }
    spans
}

/// Anchor (X, Y) of the `side`×`side` square that fits entirely within
/// the beam and whose closest-in point (X, Y) lies nearest the emitter;
/// ties break toward the smaller squared distance only. Spans are the
/// per-row contiguous pulled intervals; a window of `side` consecutive
/// rows admits the square iff max(first) <= min(last) - side + 1. Equal
/// squared distances keep the first (smallest-Y) window.
fn best_square(spans: &[Option<(i64, i64)>], side: i64) -> Option<(i64, i64)> {
    let mut best: Option<(i64, i64, i128)> = None; // (x, y, squared distance)
    for y0 in 0..=(spans.len() as i64 - side) {
        let (mut a_max, mut b_min, mut ok) = (i64::MIN, i64::MAX, true);
        for y in y0..y0 + side {
            match spans[y as usize] {
                Some((a, b)) => {
                    a_max = a_max.max(a);
                    b_min = b_min.min(b);
                }
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if ok && b_min - a_max >= side - 1 {
            let (x, d2) = (a_max, (a_max * a_max + y0 * y0) as i128);
            if best.map_or(true, |(_, _, bd)| d2 < bd) {
                best = Some((x, y0, d2));
            }
        }
    }
    best.map(|(x, y, _)| (x, y))
}

/// Part Two: X * 10000 + Y for the point of the 100x100 square closest to
/// the emitter that fits entirely within the tractor beam.
fn part_b(program: &str) -> i64 {
    const SIDE: i64 = 100;
    let mut y_cap = 2_000i64;
    let (x0, y0) = loop {
        let spans = compute_spans(program, y_cap);
        if let Some(anchor) = best_square(&spans, SIDE) {
            break anchor;
        }
        assert!(y_cap < 100_000, "no {SIDE}x{SIDE} square found within {y_cap} rows");
        y_cap *= 2;
    };
    // Independent end-to-end check: every point of the chosen square is pulled.
    for dy in 0..SIDE {
        for dx in 0..SIDE {
            assert_eq!(
                drone_at(program, x0 + dx, y0 + dy),
                1,
                "hole in candidate square at ({}, {})",
                x0 + dx,
                y0 + dy
            );
        }
    }
    x0 * 10000 + y0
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
    let program = load_input();
    if std::env::args().any(|a| a == "--grid") {
        for y in 0..50i64 {
            let row: String = (0..50)
                .map(|x| if drone_at(&program, x, y) == 1 { '#' } else { '.' })
                .collect();
            println!("{row}");
        }
        return;
    }
    println!(
        "Part A (points affected in the 50x50 area): {}",
        scan_count(&program, 50)
    );
    println!(
        "Part B (X*10000 + Y for the 100x100 square's closest point): {}",
        part_b(&program)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_arrive_x_then_y() {
        // Toy programs (no real input needed): echo the first value read ->
        // that must be X; echo the second -> that must be Y.
        assert_eq!(drone_at("3,30,4,30,99", 7, 9), 7);
        assert_eq!(drone_at("3,30,3,31,4,31,99", 7, 9), 9);
    }

    #[test]
    fn origin_is_always_pulled() {
        // X=0, Y=0 sits directly in front of the emitter: always pulled.
        let program = load_input();
        assert_eq!(drone_at(&program, 0, 0), 1);
    }

    #[test]
    fn best_square_picks_nearest_anchor() {
        // side 3: rows 0-2 admit anchor (5,0) (d^2=25), rows 4-6 admit
        // (0,4) (d^2=16); the nearer anchor wins.
        let mut spans: Vec<Option<(i64, i64)>> = vec![None; 10];
        for s in spans.iter_mut().take(3) {
            *s = Some((5, 7));
        }
        for s in spans.iter_mut().skip(4).take(3) {
            *s = Some((0, 2));
        }
        assert_eq!(best_square(&spans, 3), Some((0, 4)));
    }

    #[test]
    fn best_square_rejects_windows_with_holes_or_narrow_rows() {
        // Hole rows placed so every 3-row window contains one.
        let mut spans: Vec<Option<(i64, i64)>> = vec![Some((0, 9)); 8];
        for h in [1, 4, 7] {
            spans[h] = None;
        }
        assert_eq!(best_square(&spans, 3), None);
        // Rows too narrow for the side also fail.
        let spans2: Vec<Option<(i64, i64)>> = vec![Some((0, 1)); 8];
        assert_eq!(best_square(&spans2, 3), None);
    }

    #[test]
    fn best_square_matches_statement_example() {
        // The Part Two statement's worked picture, transcribed from the live
        // day page: 'O' marks the 10x10 square that fits entirely within the
        // beam (overwriting beam cells) and its closest point is X=25, Y=20.
        let picture = "\
#.......................................
.#......................................
..##....................................
...###..................................
....###.................................
.....####...............................
......#####.............................
......######............................
.......#######..........................
........########........................
.........#########......................
..........#########.....................
...........##########...................
...........############.................
............############................
.............#############..............
..............##############............
...............###############..........
................###############.........
................#################.......
.................########OOOOOOOOOO.....
..................#######OOOOOOOOOO#....
...................######OOOOOOOOOO###..
....................#####OOOOOOOOOO#####
.....................####OOOOOOOOOO#####
.....................####OOOOOOOOOO#####
......................###OOOOOOOOOO#####
.......................##OOOOOOOOOO#####
........................#OOOOOOOOOO#####
.........................OOOOOOOOOO#####
..........................##############
..........................##############
...........................#############
............................############
.............................###########";
        let mut spans: Vec<Option<(i64, i64)>> = Vec::new();
        for row in picture.lines() {
            let mut a = None;
            let mut b = i64::MIN;
            for (x, c) in row.chars().enumerate() {
                if c == '#' || c == 'O' {
                    a.get_or_insert(x as i64);
                    b = b.max(x as i64);
                }
            }
            spans.push(a.map(|a| (a, b)));
        }
        assert_eq!(best_square(&spans, 10), Some((25, 20)));
    }
}