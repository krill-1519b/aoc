use std::env;
use std::fs;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Pos {
    x: i64,
    y: i64,
    z: i64,
}

#[derive(Clone, Copy)]
struct Bot {
    pos: Pos,
    r: i64,
}

fn manhattan(a: Pos, b: Pos) -> i64 {
    (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs()
}

/// Parses lines of the form `pos=<x,y,z>, r=n`.
fn parse(input: &str) -> Vec<Bot> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let rest = line
                .strip_prefix("pos=<")
                .and_then(|r| r.split_once('>'))
                .unwrap_or_else(|| panic!("bad pos line {:?}", line));
            let mut f = rest.0.split(',');
            let pos = Pos {
                x: f.next().expect("x").trim().parse().expect("x"),
                y: f.next().expect("y").trim().parse().expect("y"),
                z: f.next().expect("z").trim().parse().expect("z"),
            };
            assert!(f.next().is_none(), "extra fields in pos");
            let r_part = rest.1.strip_prefix(", r=").expect("r field");
            let r: i64 = r_part.trim().parse().expect("radius");
            Bot { pos, r }
        })
        .collect()
}

/// Number of bots (including the given one) within Manhattan distance r of
/// its position.
fn in_range(bots: &[Bot], i: usize) -> usize {
    let b = bots[i];
    bots.iter()
        .filter(|o| manhattan(b.pos, o.pos) <= b.r)
        .count()
}

fn nrm(p: Pos) -> i64 {
    p.x.abs() + p.y.abs() + p.z.abs()
}

fn coord(p: Pos, axis: u8) -> i64 {
    match axis {
        0 => p.x,
        1 => p.y,
        _ => p.z,
    }
}

/// Floating-point position for line-interval geometry.
#[derive(Clone, Copy)]
struct FP {
    x: f64,
    y: f64,
    z: f64,
}

fn fp_of(p: Pos) -> FP {
    FP {
        x: p.x as f64,
        y: p.y as f64,
        z: p.z as f64,
    }
}

/// Round half up (matches the reference prototype's rounding at .5 ties).
fn jround(v: f64) -> i64 {
    (v + 0.5).floor() as i64
}

/// Part Two search state: exact coverage counts plus the running argmax.
///
/// The maximum-coverage point and the closest-to-origin point among all
/// maxima are found by three deterministic stages: climbs from every bot
/// centre, an exact line-maximum ratchet (along any line each L1 ball covers
/// one t-interval by convexity, so an event sweep gives the exact best-count
/// segment), then a multi-direction descent toward the origin over the
/// resulting plateau. Every accepted integer point is re-verified with exact
/// integer arithmetic, so float drift in the interval geometry cannot change
/// reported answers.
struct Solver<'a> {
    bots: &'a [Bot],
    /// Bot centres as floats with radii, for the interval geometry.
    fbots: Vec<(FP, f64)>,
    best_count: usize,
    best_point: Pos,
}

impl<'a> Solver<'a> {
    /// The 12 axis and face-diagonal directions used by the ratchet.
    const DIRS: [(i64, i64, i64); 12] = [
        (1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1),
        (1, 1, 0), (-1, -1, 0), (1, 0, 1), (-1, 0, -1), (0, 1, 1), (0, -1, -1),
    ];

    fn new(bots: &'a [Bot]) -> Self {
        let fbots = bots
            .iter()
            .map(|b| (fp_of(b.pos), b.r as f64))
            .collect();
        Solver {
            bots,
            fbots,
            best_count: 0,
            best_point: Pos { x: 0, y: 0, z: 0 },
        }
    }

    fn count_at(&mut self, p: Pos) -> usize {
        let c = self.bots.iter().filter(|b| manhattan(b.pos, p) <= b.r).count();
        if c > self.best_count {
            self.best_count = c;
            self.best_point = p;
        }
        c
    }

    fn cover_set(&self, p: Pos) -> Vec<usize> {
        (0..self.bots.len())
            .filter(|&i| manhattan(self.bots[i].pos, p) <= self.bots[i].r)
            .collect()
    }

    /// Median of the covering-set centres per axis; None for an empty set or
    /// when it coincides with p (no jump available). Borrows only `bots`.
    fn cover_median(&self, s: &[usize], p: Pos) -> Option<Pos> {
        if s.is_empty() {
            return None;
        }
        let mid = |k: fn(&Bot) -> i64| {
            let mut v: Vec<i64> = s.iter().map(|&i| k(&self.bots[i])).collect();
            v.sort_unstable();
            v[v.len() / 2]
        };
        let m = Pos {
            x: mid(|b| b.pos.x),
            y: mid(|b| b.pos.y),
            z: mid(|b| b.pos.z),
        };
        (m != p).then_some(m)
    }

    /// Strict-improvement climb: unit steps, then a median jump towards the
    /// covering set's centre; repeats until neither moves.
    fn climb_simple(&mut self, start: Pos) -> Pos {
        let mut p = start;
        let mut cur = self.count_at(p);
        for _ in 0..1000 {
            let mut moved = false;
            for &(dx, dy, dz) in &[(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                let q = Pos { x: p.x + dx, y: p.y + dy, z: p.z + dz };
                let c = self.count_at(q);
                if c > cur {
                    cur = c;
                    p = q;
                    moved = true;
                    break;
                }
            }
            if moved {
                continue;
            }
            let s = self.cover_set(p);
            let Some(m) = self.cover_median(&s, p) else { break };
            let c = self.count_at(m);
            if c <= cur {
                break;
            }
            cur = c;
            p = m;
        }
        p
    }

    /// Covered-t interval of bot `i` along A + t*d clipped to [t_lo, t_hi].
    /// h(t) = ||A + t*d - c||_1 is convex piecewise-linear with breakpoints
    /// where a coordinate difference changes sign; the sublevel set is one
    /// interval around the minimising breakpoint.
    fn bot_interval(&self, i: usize, a: FP, d: FP, t_lo: f64, t_hi: f64) -> Option<(f64, f64)> {
        let (c, r) = self.fbots[i];
        let mut bps: Vec<f64> = vec![t_lo, t_hi];
        for &(dk, ck, ak) in &[(d.x, c.x, a.x), (d.y, c.y, a.y), (d.z, c.z, a.z)] {
            if dk != 0.0 {
                let t = (ck - ak) / dk;
                if t > t_lo && t < t_hi {
                    bps.push(t);
                }
            }
        }
        bps.sort_by(|x, y| x.partial_cmp(y).unwrap());
        bps.dedup();
        let h = |t: f64| {
            (a.x + t * d.x - c.x).abs() + (a.y + t * d.y - c.y).abs() + (a.z + t * d.z - c.z).abs()
        };
        let mut imin = 0;
        for idx in 1..bps.len() {
            if h(bps[idx]) < h(bps[imin]) {
                imin = idx;
            }
        }
        if h(bps[imin]) > r {
            return None;
        }
        let slope = |u: f64, v: f64| -> f64 {
            let m = (u + v) / 2.0;
            let mut s = 0.0;
            for &(dk, ck, ak) in &[(d.x, c.x, a.x), (d.y, c.y, a.y), (d.z, c.z, a.z)] {
                s += dk * (ak + m * dk - ck).signum();
            }
            s
        };
        let mut lo = bps[imin];
        let mut hi = bps[imin];
        // Expand right: the first band with positive slope holds the crossing.
        for j in imin..bps.len() - 1 {
            let (u, v) = (bps[j], bps[j + 1]);
            let s = slope(u, v);
            if s == 0.0 {
                if h(v) <= r {
                    hi = v;
                    continue;
                }
                hi = u;
                break;
            }
            if h(u) + s * (v - u) <= r {
                hi = v;
                continue;
            }
            hi = u + (r - h(u)) / s;
            break;
        }
        // Expand left symmetrically.
        for j in (0..imin).rev() {
            let (u, v) = (bps[j], bps[j + 1]);
            let s = slope(u, v);
            if s == 0.0 {
                if h(u) <= r {
                    lo = u;
                    continue;
                }
                lo = v;
                break;
            }
            if h(v) - s * (v - u) <= r {
                lo = u;
                continue;
            }
            lo = v - (r - h(v)) / (-s);
            break;
        }
        Some((lo.max(t_lo), hi.min(t_hi)))
    }

    /// Exact maximum coverage along the whole line, plus every segment
    /// attaining it. Event sweep over grouped breakpoints: with
    /// A(t) = #{lo <= t} and B(t) = #{hi <= t}, the open-interior count on
    /// (t, next) is A - B and the closed-membership count at t is
    /// A - B(prev); zero-width segments (t, t) capture maxima sitting exactly
    /// on breakpoint coincidences.
    fn line_max(&self, a: FP, d: FP, t_lo: f64, t_hi: f64) -> (usize, Vec<(f64, f64)>) {
        let mut ivs = Vec::new();
        for i in 0..self.fbots.len() {
            if let Some(iv) = self.bot_interval(i, a, d, t_lo, t_hi) {
                if iv.0 <= iv.1 {
                    ivs.push(iv);
                }
            }
        }
        let mut starts: Vec<f64> = ivs.iter().map(|iv| iv.0).collect();
        let mut ends: Vec<f64> = ivs.iter().map(|iv| iv.1).collect();
        starts.sort_by(|x, y| x.partial_cmp(y).unwrap());
        ends.sort_by(|x, y| x.partial_cmp(y).unwrap());
        let mut ts: Vec<f64> = starts.clone();
        ts.extend_from_slice(&ends);
        ts.sort_by(|x, y| x.partial_cmp(y).unwrap());
        ts.dedup();
        let (mut si, mut ei) = (0usize, 0usize);
        let mut best = 0i64;
        let mut out: Vec<(f64, f64)> = Vec::new();
        for (gi, &t) in ts.iter().enumerate() {
            while si < starts.len() && starts[si] <= t {
                si += 1;
            }
            // Breakpoints are discrete, so ei here is #{hi < t}.
            let b_before = ei as i64;
            while ei < ends.len() && ends[ei] <= t {
                ei += 1;
            }
            let a_now = si as i64; // A = #{lo <= t}
            // Closed membership at t.
            let closed = a_now - b_before;
            if closed > best {
                best = closed;
                out.clear();
                out.push((t, t));
            } else if closed == best && best > 0 {
                out.push((t, t));
            }
            // Open interior (t, next breakpoint), constant over it.
            if gi + 1 < ts.len() {
                let interior = a_now - ei as i64;
                if interior > best {
                    best = interior;
                    out.clear();
                    out.push((t, ts[gi + 1]));
                } else if interior == best && best > 0 {
                    out.push((t, ts[gi + 1]));
                }
            }
        }
        (best.max(0) as usize, out)
    }

    /// Evaluate verified integer points near a segment of constant coverage.
    fn points_in_seg(&mut self, a: FP, d: FP, lo: f64, hi: f64) {
        let span = hi - lo;
        let ts: Vec<f64> = if span > 1000.0 {
            (0..=20).map(|i| lo + span * i as f64 / 20.0).collect()
        } else {
            vec![lo + span * 0.5, lo + span * 0.25, lo + span * 0.75, lo + 1e-9, hi - 1e-9]
        };
        let mut seen = std::collections::HashSet::new();
        for &t in &ts {
            let base = FP {
                x: a.x + t * d.x,
                y: a.y + t * d.y,
                z: a.z + t * d.z,
            };
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let p = Pos {
                            x: jround(base.x) + dx,
                            y: jround(base.y) + dy,
                            z: jround(base.z) + dz,
                        };
                        if seen.insert((p.x, p.y, p.z)) {
                            self.count_at(p);
                        }
                    }
                }
            }
        }
    }

    /// Ratchet: take exact line maxima through the current global best in 12
    /// directions plus the ray to the origin, jump to verified integers of
    /// strictly better segments, polish with the climber. Stops after two
    /// consecutive unimproving passes.
    fn ratchet(&mut self) {
        let mut stale = 0;
        for _ in 0..60 {
            if stale >= 2 {
                break;
            }
            let before = self.best_count;
            let q = self.best_point;
            let qf = fp_of(q);
            let cq = self.count_at(q);
            for &(dx, dy, dz) in &Self::DIRS {
                let d = FP {
                    x: dx as f64,
                    y: dy as f64,
                    z: dz as f64,
                };
                let (lb, segs) = self.line_max(qf, d, -1e9, 1e9);
                if lb > cq {
                    for &(lo, hi) in segs.iter().take(5) {
                        self.points_in_seg(qf, d, lo, hi);
                    }
                }
            }
            let d0 = FP {
                x: -(q.x as f64),
                y: -(q.y as f64),
                z: -(q.z as f64),
            };
            if d0.x != 0.0 || d0.y != 0.0 || d0.z != 0.0 {
                let (lb, segs) = self.line_max(qf, d0, 0.0, 1.0);
                if lb > cq {
                    for &(lo, hi) in segs.iter().take(5) {
                        self.points_in_seg(qf, d0, lo, hi);
                    }
                }
            }
            self.climb_simple(self.best_point);
            if self.best_count == before {
                stale += 1;
            } else {
                stale = 0;
            }
        }
    }

    /// Merged t-ranges in [t_lo, t_hi] where at least `m` bots cover;
    /// zero-width ranges mark isolated breakpoint hits. Same grouped-event
    /// sweep as `line_max`.
    fn plateau_ranges(&self, a: FP, d: FP, t_lo: f64, t_hi: f64, m: usize) -> Vec<(f64, f64)> {
        let mut ivs = Vec::new();
        for i in 0..self.fbots.len() {
            if let Some(iv) = self.bot_interval(i, a, d, t_lo, t_hi) {
                if iv.0 <= iv.1 {
                    ivs.push(iv);
                }
            }
        }
        let mut starts: Vec<f64> = ivs.iter().map(|iv| iv.0).collect();
        let mut ends: Vec<f64> = ivs.iter().map(|iv| iv.1).collect();
        starts.sort_by(|x, y| x.partial_cmp(y).unwrap());
        ends.sort_by(|x, y| x.partial_cmp(y).unwrap());
        let mut ts: Vec<f64> = starts.clone();
        ts.extend_from_slice(&ends);
        ts.sort_by(|x, y| x.partial_cmp(y).unwrap());
        ts.dedup();
        let (mut si, mut ei) = (0usize, 0usize);
        let mut out = Vec::new();
        for (gi, &t) in ts.iter().enumerate() {
            while si < starts.len() && starts[si] <= t {
                si += 1;
            }
            let b_before = ei;
            while ei < ends.len() && ends[ei] <= t {
                ei += 1;
            }
            if (si as i64) - (b_before as i64) >= m as i64 {
                out.push((t, t));
            }
            if gi + 1 < ts.len() && (si as i64) - (ei as i64) >= m as i64 {
                out.push((t, ts[gi + 1]));
            }
        }
        out
    }

    /// Best verified integer near a covered range, minimising distance to the
    /// origin.
    fn sample_on_range(&mut self, a: FP, d: FP, t1: f64, t2: f64, m: usize) -> Option<Pos> {
        let span = t2 - t1;
        let ts: Vec<f64> = if span > 1000.0 {
            (0..=20).map(|i| t1 + span * i as f64 / 20.0).collect()
        } else {
            vec![t2, t2 - span * 0.25, (t1 + t2) / 2.0, t1 + span * 0.25, t1]
        };
        let mut best: Option<Pos> = None;
        for &t in &ts {
            let base = FP {
                x: a.x + t * d.x,
                y: a.y + t * d.y,
                z: a.z + t * d.z,
            };
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let p = Pos {
                            x: jround(base.x) + dx,
                            y: jround(base.y) + dy,
                            z: jround(base.z) + dz,
                        };
                        if self.count_at(p) >= m && best.map_or(true, |b| nrm(p) < nrm(b)) {
                            best = Some(p);
                        }
                    }
                }
            }
        }
        best
    }

    /// Slide along each axis through p to the integer of its covered range
    /// minimising |coordinate|; repeat until stable.
    fn axis_slide(&mut self, mut p: Pos, m: usize) -> Pos {
        let mut changed = true;
        let mut guard = 0;
        while changed && guard < 20 {
            changed = false;
            guard += 1;
            for axis in 0..3u8 {
                let d = match axis {
                    0 => FP { x: 1.0, y: 0.0, z: 0.0 },
                    1 => FP { x: 0.0, y: 1.0, z: 0.0 },
                    _ => FP { x: 0.0, y: 0.0, z: 1.0 },
                };
                let ranges = self.plateau_ranges(fp_of(p), d, -6e8, 6e8, m);
                let pk = coord(p, axis);
                let mut target = None;
                for &(lo, hi) in &ranges {
                    if (pk as f64) >= lo - 0.5 && (pk as f64) <= hi + 0.5 {
                        target = Some((lo, hi));
                        break;
                    }
                }
                let Some((lo, hi)) = target else { continue };
                let c_lo = pk as f64 + lo;
                let c_hi = pk as f64 + hi;
                let cx = if c_lo <= 0.0 && 0.0 <= c_hi {
                    0
                } else if c_lo.abs() <= c_hi.abs() {
                    c_lo.ceil() as i64
                } else {
                    c_hi.floor() as i64
                };
                let mut q = p;
                match axis {
                    0 => q.x = cx,
                    1 => q.y = cx,
                    _ => q.z = cx,
                }
                if cx != pk && self.count_at(q) >= m {
                    p = q;
                    changed = true;
                }
            }
        }
        p
    }

    /// Alternate exact segment sweeps toward the origin and axis slides.
    fn converge(&mut self, seed: Pos, m: usize) -> Option<Pos> {
        let mut p = seed;
        if self.count_at(p) < m {
            return None;
        }
        for _ in 0..30 {
            let d = FP {
                x: -(p.x as f64),
                y: -(p.y as f64),
                z: -(p.z as f64),
            };
            if d.x == 0.0 && d.y == 0.0 && d.z == 0.0 {
                break;
            }
            let ranges = self.plateau_ranges(fp_of(p), d, 0.0, 1.0, m);
            if ranges.is_empty() {
                break;
            }
            let mut best_r = ranges[0];
            for &r in &ranges {
                if r.1 > best_r.1 {
                    best_r = r;
                }
            }
            let Some(q) = self.sample_on_range(fp_of(p), d, best_r.0, best_r.1, m) else { break };
            if nrm(q) >= nrm(p) {
                break;
            }
            p = q;
            p = self.axis_slide(p, m);
        }
        Some(p)
    }

    fn prims() -> Vec<(i64, i64, i64)> {
        let mut v = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if dx != 0 || dy != 0 || dz != 0 {
                        v.push((dx, dy, dz));
                    }
                }
            }
        }
        v
    }

    /// Descent along all 26 primitive directions plus the origin ray: in each
    /// direction take every covered range, compute the exact min-|p| real
    /// point inside it (|p| is convex piecewise-linear along a line), verify
    /// nearby integers, keep anything strictly closer.
    fn dir_descent(&mut self, p: Pos, m: usize) -> Option<Pos> {
        let mut best: Option<Pos> = None;
        let t_max = 4e8;
        let mut dirs: Vec<FP> = Self::prims()
            .into_iter()
            .map(|(x, y, z)| FP {
                x: x as f64,
                y: y as f64,
                z: z as f64,
            })
            .collect();
        dirs.push(FP {
            x: -(p.x as f64),
            y: -(p.y as f64),
            z: -(p.z as f64),
        });
        for d in dirs {
            let ranges = self.plateau_ranges(fp_of(p), d, 0.0, t_max, m);
            for &(t1, t2) in &ranges {
                let mut ts = vec![t1, t2];
                for &(dk, pk) in &[(d.x, p.x as f64), (d.y, p.y as f64), (d.z, p.z as f64)] {
                    if dk != 0.0 {
                        let tk = -pk / dk;
                        if tk > t1 && tk < t2 {
                            ts.push(tk);
                        }
                    }
                }
                for &tc in &ts {
                    let base = FP {
                        x: p.x as f64 + tc * d.x,
                        y: p.y as f64 + tc * d.y,
                        z: p.z as f64 + tc * d.z,
                    };
                    for dx in -1..=1 {
                        for dy in -1..=1 {
                            for dz in -1..=1 {
                                let q = Pos {
                                    x: jround(base.x) + dx,
                                    y: jround(base.y) + dy,
                                    z: jround(base.z) + dz,
                                };
                                if self.count_at(q) >= m && best.map_or(true, |b| nrm(q) < nrm(b))
                                {
                                    best = Some(q);
                                }
                            }
                        }
                    }
                }
            }
        }
        if best.map_or(false, |b| nrm(b) < nrm(p)) {
            best
        } else {
            None
        }
    }

    /// Capped BFS over the plateau neighbourhood of a seed (unit steps,
    /// coverage >= m); returns the qualifying neighbours, seed excluded.
    fn plateau_bfs(&mut self, seed: Pos, cap: usize, m: usize) -> Vec<Pos> {
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        seen.insert((seed.x, seed.y, seed.z));
        let mut q: Vec<Pos> = vec![seed];
        let mut head = 0;
        while head < q.len() && out.len() < cap {
            let p = q[head];
            head += 1;
            for &(dx, dy, dz) in &[(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                let nb = Pos {
                    x: p.x + dx,
                    y: p.y + dy,
                    z: p.z + dz,
                };
                if seen.insert((nb.x, nb.y, nb.z)) && self.count_at(nb) >= m {
                    q.push(nb);
                    out.push(nb);
                }
            }
        }
        out
    }

    /// One lateral hop: slide far along +/- axes across the plateau, re-
    /// converge each landing, keep anything closer to the origin.
    fn lateral_best(&mut self, p: Pos, m: usize) -> Option<Pos> {
        let mut best: Option<Pos> = None;
        for axis in 0..3u8 {
            for s in [1i64, -1] {
                let mut d = FP { x: 0.0, y: 0.0, z: 0.0 };
                match axis {
                    0 => d.x = s as f64,
                    1 => d.y = s as f64,
                    _ => d.z = s as f64,
                }
                let ranges = self.plateau_ranges(fp_of(p), d, 0.0, 5e7, m);
                if ranges.is_empty() {
                    continue;
                }
                let mut sorted = ranges.clone();
                sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                for &(t1, t2) in sorted.iter().take(2) {
                    if let Some(q) = self.sample_on_range(fp_of(p), d, t1, t2, m) {
                        if let Some(rp) = self.converge(q, m) {
                            if nrm(rp) < nrm(p) && best.map_or(true, |b| nrm(rp) < nrm(b)) {
                                best = Some(rp);
                            }
                        }
                    }
                }
            }
        }
        best
    }

    /// Stage 3: minimise distance to the origin over {coverage == max}. Seeds
    /// are the ratchet witness plus the six extreme points of its BFS plateau
    /// neighbourhood; per seed, converge/descend/hop until stable.
    fn minimize(&mut self) -> (usize, i64) {
        let m = self.best_count;
        let witness = self.best_point;
        let bfs = self.plateau_bfs(witness, 4000, m);
        let mut seeds: Vec<Pos> = vec![witness];
        for axis in 0..3u8 {
            for s in [1i64, -1] {
                let mut bp: Option<Pos> = None;
                for &q in &bfs {
                    let val = s * (coord(q, axis) - coord(witness, axis));
                    let best_val = bp
                        .map(|b| s * (coord(b, axis) - coord(witness, axis)))
                        .unwrap_or(i64::MIN);
                    if val > best_val {
                        bp = Some(q);
                    }
                }
                if let Some(b) = bp {
                    seeds.push(b);
                }
            }
        }
        let mut cur: Option<Pos> = None;
        for s in seeds {
            let Some(mut p) = self.converge(s, m) else { continue };
            let mut guard = 0;
            let mut changed = true;
            while changed && guard < 10 {
                changed = false;
                guard += 1;
                if let Some(d1) = self.dir_descent(p, m) {
                    p = d1;
                    changed = true;
                    continue;
                }
                if let Some(lb) = self.lateral_best(p, m) {
                    p = self.converge(lb, m).unwrap_or(lb);
                    changed = true;
                }
            }
            if self.count_at(p) >= m && cur.map_or(true, |c| nrm(p) < nrm(c)) {
                cur = Some(p);
            }
        }
        (m, cur.map(nrm).unwrap_or_else(|| nrm(witness)))
    }
}

/// Part Two: (maximum coverage, shortest distance from the origin to a
/// point attaining it).
fn part_b(bots: &[Bot]) -> (usize, i64) {
    let mut solver = Solver::new(bots);
    for b in bots {
        solver.climb_simple(b.pos);
    }
    solver.ratchet();
    solver.minimize()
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
    let bots = parse(&input);
    // Strongest = largest signal radius; fail loudly on a tie rather than
    // guessing, since the statement gives no tie-break.
    let best = bots.iter().enumerate().map(|(i, b)| (b.r, i)).max_by_key(|&(r, _)| r);
    let (best_r, best_i) = best.expect("at least one bot");
    let tied = bots.iter().filter(|b| b.r == best_r).count();
    assert_eq!(tied, 1, "tie for strongest nanobot");
    println!(
        "Part A (nanobots in range of the strongest): {}",
        in_range(&bots, best_i)
    );
    let (max_count, min_dist) = part_b(&bots);
    println!(
        "Part B (coverage max {}, closest-to-origin among those): {}",
        max_count, min_dist
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The statement example (coordinates reconstructed from its bullet
    /// list, which names every position and its distance verdict).
    const EXAMPLE: &str = "\
pos=<0,0,0>, r=4
pos=<1,0,0>, r=1
pos=<4,0,0>, r=3
pos=<0,2,0>, r=1
pos=<0,5,0>, r=3
pos=<0,0,3>, r=1
pos=<1,1,1>, r=1
pos=<1,1,2>, r=1
pos=<1,3,1>, r=1";

    #[test]
    fn parse_example() {
        let bots = parse(EXAMPLE);
        assert_eq!(bots.len(), 9);
        assert_eq!(bots[0].pos, Pos { x: 0, y: 0, z: 0 });
        assert_eq!(bots[0].r, 4);
        assert_eq!(bots[8].pos, Pos { x: 1, y: 3, z: 1 });
        assert_eq!(bots[8].r, 1);
    }

    #[test]
    fn example_strongest_covers_seven() {
        let bots = parse(EXAMPLE);
        // Each bullet's verdict, straight from the statement.
        assert_eq!(manhattan(Pos { x: 0, y: 0, z: 0 }, Pos { x: 4, y: 0, z: 0 }), 4);
        assert_eq!(manhattan(Pos { x: 0, y: 0, z: 0 }, Pos { x: 1, y: 3, z: 1 }), 5);
        let best = bots
            .iter()
            .enumerate()
            .map(|(i, b)| (b.r, i))
            .max_by_key(|&(r, _)| r)
            .expect("bots")
            .1;
        assert_eq!(best, 0);
        assert_eq!(in_range(&bots, best), 7);
    }

    #[test]
    fn real_input_shape() {
        let bots = parse(&load_input());
        assert_eq!(bots.len(), 1000);
        assert!(bots.iter().all(|b| b.r > 0));
    }

    /// Part Two statement example; brute-force box scan agrees (see
    /// .qwen/tmp/aoc2018/day23-example-truth.js).
    const EXAMPLE_PART_B: &str = "\
pos=<10,12,12>, r=2
pos=<12,14,12>, r=2
pos=<16,12,12>, r=4
pos=<14,14,14>, r=6
pos=<50,50,50>, r=200
pos=<10,10,10>, r=5";

    #[test]
    fn example_part_two() {
        let bots = parse(EXAMPLE_PART_B);
        assert_eq!(part_b(&bots), (5, 36));
    }
}