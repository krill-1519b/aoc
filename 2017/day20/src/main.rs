use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::PathBuf;

fn load_input() -> String {
    for base in [
        PathBuf::from("."),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    ] {
        let p = base.join("input.txt");
        if let Ok(s) = fs::read_to_string(&p) {
            return s;
        }
    }
    eprintln!("could not find input.txt");
    std::process::exit(1);
}

/// One particle of the swarm as listed in the GPU's buffer: position,
/// velocity and acceleration, each a signed triple `p=<X,Y,Z>` etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Particle {
    pub idx: usize,
    pub p: [i64; 3],
    pub v: [i64; 3],
    pub a: [i64; 3],
}

/// Advance one particle through ONE simultaneous tick, exactly in the
/// order the statement prescribes: every velocity component gets its
/// acceleration first, then every position component gets its NEW velocity.
pub fn tick(pt: &mut Particle) {
    for i in 0..3 {
        pt.v[i] += pt.a[i];
    }
    for i in 0..3 {
        pt.p[i] += pt.v[i];
    }
}

/// Position after exactly `t` ticks, without stepping: `x_t = x_0 + v_0·t
/// + a·t·(t+1)/2` per axis (derived from the update order above; pinned by
/// the statement frames in the tests).
pub fn pos_at(pt: &Particle, t: i64) -> [i64; 3] {
    let mut q = [0i64; 3];
    for i in 0..3 {
        q[i] = pt.p[i]
            + pt.v[i] * t
            + pt.a[i] * (t as i128 * (t as i128 + 1) / 2) as i64;
    }
    q
}

pub fn manhattan(p: [i64; 3]) -> i128 {
    p.map(|x| x.abs() as i128).iter().sum()
}

/// Parse the particle listing. Framing blank lines are tolerated (dropped);
/// an interior blank line, any deviation from the exact statement grammar
/// `p=<x,y,z>, v=<x,y,z>, a=<x,y,z>` (separator must be one comma+space;
/// components are plain integers), or a component outside i64 yields
/// `None`.
pub fn parse_particles(input: &str) -> Option<Vec<Particle>> {
    let raw: Vec<&str> = input.lines().collect();
    let first = raw.iter().position(|l| !l.trim().is_empty())?;
    let last = raw.iter().rposition(|l| !l.trim().is_empty())?;
    if raw[first..=last].iter().any(|l| l.trim().is_empty()) {
        return None;
    }
    let mut out = Vec::with_capacity(last - first + 1);
    for (n, line) in raw[first..=last].iter().enumerate() {
        let (p, v, a) = parse_line(line)?;
        out.push(Particle { idx: n, p, v, a });
    }
    Some(out)
}

fn parse_int(s: &str) -> Option<i64> {
    // The statement itself writes the first component of some blocks with a
    // space after '<' ("< 3,0,0>"); spaces immediately before the number are
    // tolerated, nowhere else.
    let s = s.trim_start_matches(' ');
    let (sign, digits) = match s.strip_prefix('-') {
        Some(d) => (-1i64, d),
        None => (1, s),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mag: i128 = digits.parse().ok()?;
    if mag > i64::MAX as i128 {
        return None;
    }
    Some(sign * (mag as i64))
}

/// Consume one `<x,y,z>` block starting at `s`; returns the triple and the
/// remaining suffix. Refuses empty/blank components and non-integer text.
fn parse_triple_block(s: &str) -> Option<([i64; 3], &str)> {
    let rest = s.strip_prefix('<')?;
    let close = rest.find('>')?;
    let inner = &rest[..close];
    let fields: Vec<&str> = inner.split(',').collect();
    if fields.len() != 3 || fields.iter().any(|f| f.is_empty()) {
        return None;
    }
    let vals: Vec<i64> = fields.iter().map(|f| parse_int(f)).collect::<Option<_>>()?;
    Some(([vals[0], vals[1], vals[2]], &rest[close + 1..]))
}

fn parse_line(line: &str) -> Option<([i64; 3], [i64; 3], [i64; 3])> {
    let t = line.trim();
    let (p, r1) = parse_triple_block(t.strip_prefix("p=")?)?;
    let (v, r2) = parse_triple_block(r1.strip_prefix(", v=")?)?;
    let (a, tail) = parse_triple_block(r2.strip_prefix(", a=")?)?;
    if !tail.is_empty() {
        return None;
    }
    Some((p, v, a))
}

/// Which particle stays closest to <0,0,0> in the long term?
///
/// Two independent mechanisms, which must agree (asserted on the served
/// input): the asymptotic ordering below, and the exact Manhattan census at
/// two far-apart times using the closed-form position. Ties keep the
/// smallest index.
pub fn part_one(input: &str) -> Option<usize> {
    let pts = parse_particles(input)?;
    let by_asymptotic = argmin_key(&pts, |pt| asymptotic_key(pt));
    let by_census = far_time_argmin(&pts);
    assert_eq!(
        by_asymptotic, by_census,
        "asymptotic key and far-time census disagree"
    );
    Some(by_census)
}

/// The lexicographic winner of the eventual-distance ranking. With
/// `x(t) = P + Vt + (A/2)t(t+1)` per axis, the Manhattan distance grows
/// like `(Σ|A|)·t²/2 + L·t + const`, where per axis the linear term is
/// `|V|` when `A = 0` (pure drift) and `sign(A)·(V + A/2)` otherwise (the
/// sign settles permanently). So rank by:
/// 1. total |acceleration| — a strict difference can never be beaten back;
/// 2. that linear sum L (compared doubled, as integers);
/// 3. constant offsets cannot flip the order, so keep the lower index.
pub fn asymptotic_key(pt: &Particle) -> (i64, i64) {
    let mut quad = 0i64;
    let mut lin2 = 0i64; // twice the persistent linear growth
    for i in 0..3 {
        quad += pt.a[i].abs();
        if pt.a[i] == 0 {
            lin2 += 2 * pt.v[i].abs();
        } else {
            let s = if pt.a[i] > 0 { 1 } else { -1 };
            lin2 += s * (2 * pt.v[i] + pt.a[i]);
        }
    }
    (quad, lin2)
}

/// Exact argument-minimum of the Manhattan distance at a far time `T` (and,
/// as a stability witness, at `5T` — beyond both the closed form makes the
/// ordering rigid, so a mismatch would mean `T` was too small).
const FAR_T: i64 = 1_000_000;

pub fn far_time_argmin(pts: &[Particle]) -> usize {
    let pick = |t: i64| -> (usize, i128) {
        pts.iter()
            .map(|pt| (pt.idx, manhattan(pos_at(pt, t))))
            .min_by_key(|&(i, d)| (d, i))
            .unwrap()
    };
    let (i_t, _) = pick(FAR_T);
    let (i_5t, _) = pick(FAR_T * 5);
    assert_eq!(i_t, i_5t, "far-time winner not stable between T and 5T");
    i_t
}

fn argmin_key<F>(pts: &[Particle], key: F) -> usize
where
    F: Fn(&Particle) -> (i64, i64),
{
    pts.iter()
        .map(|pt| (key(pt), pt.idx))
        .min()
        .map(|(_, i)| i)
        .unwrap()
}

/// Part Two: "remove any particles that collide" — particles collide when
/// their (post-update) positions ever exactly match; whole matching groups
/// are destroyed at once and can never collide again afterwards ("more
/// than two particles can collide at the same time and place"). Returns
/// the surviving indices in original order; `Err(())` if collisions are
/// still happening at the safety horizon.
pub fn resolve_collisions(pts: &[Particle]) -> Result<Vec<usize>, ()> {
    const CAP: u64 = 1_000_000; // generous: raw coincidence census stops far below
    let mut alive: Vec<bool> = vec![true; pts.len()];
    let mut cur: Vec<Particle> = pts.to_vec();
    let mut t: u64 = 0;
    loop {
        t += 1;
        for pt in &mut cur {
            tick(pt);
        }
        let mut by_pos: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, pt) in cur.iter().enumerate() {
            if alive[i] {
                by_pos.entry(pt.p).or_default().push(i);
            }
        }
        let groups: Vec<Vec<usize>> =
            by_pos.into_values().filter(|g| g.len() >= 2).collect();
        if groups.is_empty() {
            // A clean tick alone proves nothing about LATER ticks (two
            // converging particles may only meet for the first time long
            // from now), so demand a certificate instead: NO pair of
            // survivors coincides at ANY later tick.
            if !no_future_meeting(&cur, &alive) {
                return Ok((0..cur.len()).filter(|&i| alive[i]).collect());
            }
        } else {
            for g in &groups {
                for &i in g {
                    alive[i] = false;
                }
            }
        }
        if t == CAP {
            return Err(());
        }
    }
}

/// Integer offsets `s > 0` (in ticks from NOW, measured against the
/// current state) at which two particles share this ONE axis. Each
/// coordinate obeys `x(s) = dp + dv·s + da·s(s+1)/2`, so the axis
/// difference solves `da·s² + (2dv + da)·s + 2dp = 0` over the integers.
/// `None` means the axis agrees at every tick from now on.
fn axis_candidates(dp: i64, dv: i64, da: i64) -> Option<HashSet<u64>> {
    let mut out = HashSet::new();
    if da != 0 {
        let a = da as i128;
        let b = 2 * (dv as i128) + da as i128;
        let c = 2 * (dp as i128);
        let d = b * b - 4 * a * c;
        if d < 0 || d > i128::from(u64::MAX) {
            return Some(out);
        }
        let sq = (d as u64).isqrt();
        if sq as i128 * sq as i128 != d {
            return Some(out);
        }
        // Roots of `a·s² + b·s + c = 0`: `s = (−b ± √d) / (2a)`.
        for r in [-b + sq as i128, -b - sq as i128] {
            let den = 2 * a;
            if r % den == 0 {
                let s = r / den;
                if s > 0 && s <= i128::from(u64::MAX) {
                    out.insert(s as u64);
                }
            }
        }
    } else if dv != 0 {
        let n = -(dp as i128);
        let den = dv as i128;
        if n % den == 0 && n / den > 0 && n / den <= i128::from(u64::MAX) {
            out.insert((n / den) as u64);
        }
    } else if dp != 0 {
        return Some(out); // permanently offset on this axis
    } else {
        return None; // identical trajectory on this axis
    }
    Some(out)
}

/// True iff some pair of ALIVE particles matches on all three axes at a
/// common offset strictly after the given clean tick. Exact integer
/// arithmetic throughout.
fn no_future_meeting(cur: &[Particle], alive: &[bool]) -> bool {
    let ids: Vec<usize> = (0..cur.len()).filter(|&i| alive[i]).collect();
    for x in 0..ids.len() {
        for y in (x + 1)..ids.len() {
            let (pi, pj) = (&cur[ids[x]], &cur[ids[y]]);
            // Per axis: None = agrees forever; Some(set) = finite meeting
            // offsets (possibly empty = dead axis). Two identical full
            // trajectories would have coincided just now and been removed,
            // so that diagonal cannot occur among survivors.
            let mut restricted: Option<HashSet<u64>> = None;
            for axis in 0..3 {
                let cand = axis_candidates(
                    pi.p[axis] - pj.p[axis],
                    pi.v[axis] - pj.v[axis],
                    pi.a[axis] - pj.a[axis],
                );
                match (restricted.take(), cand) {
                    (Some(prev), Some(nc)) => {
                        restricted = Some(
                            prev.into_iter().filter(|&s| nc.contains(&s)).collect(),
                        );
                    }
                    (Some(prev), None) => restricted = Some(prev),
                    (None, Some(nc)) => restricted = Some(nc),
                    (None, None) => {}
                }
                if matches!(&restricted, Some(s) if s.is_empty()) {
                    break; // this pair never fully re-meets
                }
            }
            // Unrestricted (identical trajectories, impossible here) or a
            // non-empty intersection ⇒ one more meeting ahead.
            if restricted.is_none() || !matches!(&restricted, Some(s) if s.is_empty()) {
                return true;
            }
        }
    }
    false
}

/// How many particles are left after all collisions are resolved?
pub fn part_two(input: &str) -> Option<usize> {
    let pts = parse_particles(input)?;
    resolve_collisions(&pts).ok().map(|v| v.len())
}

fn main() {
    let txt = load_input();
    match part_one(&txt) {
        Some(i) => println!("Part A (particle staying closest long-term) : {i}"),
        None => eprintln!("Part A: could not parse the particle list"),
    }
    match part_two(&txt) {
        Some(n) => println!("Part B (particles left after all collisions) : {n}"),
        None => eprintln!("Part B: swarm does not settle within the horizon"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The full statement example, pinned verbatim from the live page (the
    /// code span's leading-space style kept: note `< 3,0,0>` vs `<-1,0,0>` —
    /// both styles occur in the official listing).
    const STATEMENT_EXAMPLE: &str = "p=< 3,0,0>, v=< 2,0,0>, a=<-1,0,0>\np=< 4,0,0>, v=< 0,0,0>, a=<-2,0,0>";

    /// All four number-line frames drawn in the statement, after each of
    /// the three shown updates (positions marked `(0)`/`(1)` in the diagram
    /// column): initial 3 / 4 → 4 / 2 → 4 / -2 → 3 / -8, with velocities 1/-2
    /// then 0/-4 then -1/-6, accelerations -1/-2 unchanged.
    #[test]
    fn statement_example_frames() {
        let mut pts = parse_particles(STATEMENT_EXAMPLE).expect("statement example parses");
        assert_eq!(pts.len(), 2);
        assert_eq!(
            (pts[0].p, pts[0].v, pts[0].a),
            (
                [3, 0, 0],
                [2, 0, 0],
                [-1, 0, 0]
            ),
            "frame 0 (initial)"
        );
        assert_eq!((pts[1].p, pts[1].v, pts[1].a), (
            [4, 0, 0],
            [0, 0, 0],
            [-2, 0, 0]
        ));
        // Frame 1
        for pt in &mut pts {
            tick(pt);
        }
        assert_eq!(pts[0].p, [4, 0, 0], "tick 1: particle 0 at 4");
        assert_eq!(pts[0].v, [1, 0, 0]);
        assert_eq!(pts[1].p, [2, 0, 0], "tick 1: particle 1 at 2");
        assert_eq!(pts[1].v, [-2, 0, 0]);
        // Frame 2
        for pt in &mut pts {
            tick(pt);
        }
        assert_eq!(pts[0].p, [4, 0, 0], "tick 2: particle 0 still at 4");
        assert_eq!(pts[0].v, [0, 0, 0]);
        assert_eq!(pts[1].p, [-2, 0, 0], "tick 2: particle 1 crossed to -2");
        assert_eq!(pts[1].v, [-4, 0, 0]);
        // Frame 3
        for pt in &mut pts {
            tick(pt);
        }
        assert_eq!(pts[0].p, [3, 0, 0], "tick 3: particle 0 at 3");
        assert_eq!(pts[0].v, [-1, 0, 0]);
        assert_eq!(pts[1].p, [-8, 0, 0], "tick 3: particle 1 running away at -8");
        assert_eq!(pts[1].v, [-6, 0, 0]);
    }

    /// "At this point, particle 1 will never be closer to <0,0,0> than
    /// particle 0, and so, in the long run, particle 0 will stay closest."
    #[test]
    fn statement_example_winner() {
        assert_eq!(part_one(STATEMENT_EXAMPLE), Some(0));
    }

    /// The closed form agrees with step-by-step ticking at arbitrary horizons
    /// and preserves i64 safety on the way there.
    #[test]
    fn closed_form_matches_stepwise_ticks() {
        let pts = parse_particles(STATEMENT_EXAMPLE).expect("parses");
        let mut stepped = pts.clone();
        for k in 1..=40 {
            for pt in &mut stepped {
                tick(pt);
            }
            for (slot, pt) in pts.iter().enumerate() {
                assert_eq!(pos_at(pt, k), stepped[slot].p, "closed form @ t={k}");
            }
        }
        // Also a mixed-acceleration vector where all axes move differently.
        let mixed = parse_particles("p=<-7,11,-3>, v=< 5,-9,2>, a=< 0,3,-1>")
            .expect("mixed parses");
        let mut ms = mixed.clone();
        for _ in 0..17 {
            tick(&mut ms[0]);
        }
        assert_eq!(pos_at(&mixed[0], 17), ms[0].p, "mixed-axis closed form @ t=17");
    }

    /// Quadratic dominance: LESS total |a| always wins outright; among
    /// equal |a|-sums the persistent LINEAR drift decides (frozen axes
    /// contribute |v|; accelerating axes sign(a)·(v + a/2)); opposite
    /// a-signs are equivalent since distances grow like |a|·t²/2 either
    /// way.
    #[test]
    fn asymptotic_ranking_rules() {
        // Same |a| sum; i has permanent v on its frozen axis, j does not.
        let a = parse_particles("p=<0,0,0>, v=<0,7,0>, a=<-1,0,0>\np=<0,0,0>, v=<0,0,0>, a=< 1,0,0>")
            .expect("parses");
        assert_eq!(a[0].a, [-1, 0, 0]);
        // i: frozen-y drift 2·7 plus the accelerating-x residual 2·0+(-1)
        // with sign flip -> +1 => 15. j: just +1 from its own axis.
        assert_eq!(asymptotic_key(&a[0]), (1, 15));
        assert_eq!(asymptotic_key(&a[1]), (1, 1));
        assert_eq!(far_time_argmin(&a), 1, "less persistent growth wins the |a|-tie");
        // Smaller |a| sum always wins, no matter the velocity head start
        // (the fast particle turns around under -1 acceleration while the
        // other waits out -2 — quadratic ½t² beats t²).
        let b = parse_particles("p=<0,0,0>, v=<50,0,0>, a=<-1,0,0>\np=<0,0,0>, v=<0,0,0>, a=<0,-2,0>")
            .expect("parses");
        assert_eq!(far_time_argmin(&b), 0, "|a|=1 eventually beats |a|=2 despite v=50");
        // Frozen-with-zero-everything beats drifting-frozen on |a|-ties.
        let c = parse_particles("p=<9,0,0>, v=<0,0,0>, a=<0,0,0>\np=<0,0,0>, v=<3,0,0>, a=<0,0,0>")
            .expect("parses");
        assert_eq!(far_time_argmin(&c), 0, "frozen particle stays put forever");
    }

    /// Parser rejection matrix: the grammar is exact; everything the
    /// statement never shows must fail.
    #[test]
    fn parser_rejects_bad_lines() {
        for bad in [
            "",
            "   \n\n",                       // framing blanks only
            "p=<1,2,3>, v=<1,2,3>, a=<1,2,3>\n\np=<0,0,0>, v=<0,0,0>, a=<0,0,0>", // interior blank
            "p=<1,2,3>, v=<1,2,3>",          // missing a
            "p=<1,2>, v=<1,2,3>, a=<1,2,3>", // two components
            "p=<1,2,,3>, v=<1,2,3>, a=<1,2,3>", // blank component
            "p=<1,2,3 >, v=<1,2,3>, a=<1,2,3>", // inner space before >
            "p=<1,2,3> , v=<1,2,3>, a=<1,2,3>", // space before comma
            "p=<1,2,3>,v=<1,2,3>, a=<1,2,3>",  // no space after comma
            "q=<1,2,3>, v=<1,2,3>, a=<1,2,3>", // wrong label
            "p=<1,2,3>, w=<1,2,3>, a=<1,2,3>", // wrong middle label
            "p=<1,2,x>, v=<1,2,3>, a=<1,2,3>", // letter
            "p=<+1,2,3>, v=<1,2,3>, a=<1,2,3>", // explicit plus
            "p=<1.,2,3>, v=<1,2,3>, a=<1,2,3>", // decimal point
            "p=<99999999999999999999,0,0>, v=<1,2,3>, a=<1,2,3>", // overflow
            "p=<1,2,3>, v=<1,2,3>, a=<1,2,3> zzz", // trailing junk
            "p=<1,2,3>, v=<1,2,3>, a=<1,2,3><1,2,3>", // glued extra block
        ] {
            assert_eq!(parse_particles(bad), None, "should reject {bad:?}");
        }
        // Both spacing styles the statement itself uses must pass.
        let ok = parse_particles("p=< 1,2,3>, v=<1, 2,3>, a=<1,2, 3>").expect("inner spaces ok");
        assert_eq!(ok[0].p, [1, 2, 3]);
        assert_eq!(ok[0].v, [1, 2, 3]);
        // Negative zero is plain zero (it IS an integer in this grammar).
        let nz = parse_particles("p=<-0,2,3>, v=<1,2,3>, a=<1,2,3>").expect("-0 ok");
        assert_eq!(nz[0].p, [0, 2, 3]);
        // Framing blank lines around a good listing are fine.
        let framed = parse_particles("\n\np=<1,2,3>, v=<4,5,6>, a=<7,8,9>\n\t\n").expect("framed ok");
        assert_eq!(framed[0].p, [1, 2, 3]);
    }

    /// The served listing: anchors pinned from the raw bytes.
    #[test]
    fn real_input_shape() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(txt.as_bytes().len(), 49845, "exact byte length");
        let pts = parse_particles(&txt).expect("parses");
        assert_eq!(pts.len(), 1000, "one line per particle, 0..=999");
        let range = |f: fn(&Particle) -> [i64; 3]| -> ([i64; 3], [i64; 3]) {
            let mins = pts.iter().fold([0i64; 3], |m, p| {
                [m[0].min(f(p)[0]), m[1].min(f(p)[1]), m[2].min(f(p)[2])]
            });
            let maxs = pts.iter().fold([0i64; 3], |m, p| {
                [m[0].max(f(p)[0]), m[1].max(f(p)[1]), m[2].max(f(p)[2])]
            });
            (mins, maxs)
        };
        // Independent node census over the same bytes.
        assert_eq!(
            range(|p| p.p),
            (
                [-13141, -11292, -15254],
                [12876, 15070, 12696]
            )
        );
        assert_eq!(range(|p| p.v), ([-482, -507, -486], [492, 504, 485]));
        assert_eq!(range(|p| p.a), ([-34, -34, -36], [35, 38, 38]));
    }

    /// End-to-end anchor, independently reproduced by a separate Node
    /// implementation over the same bytes (`.qwen/tmp/day20_p1_xcheck.js`):
    /// analytic key, closed-form census at t=1e9/5e9 and literal ticking to
    /// t=2e5 all agree on particle 308.
    #[test]
    fn real_input_part_one() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_one(&txt), Some(308));
    }

    /// End-to-end Part-Two anchor over the served listing, independently
    /// reproduced by an EVENT-BASED Node implementation
    /// (`.qwen/tmp/day20_p2_xcheck.js`: precomputed pairwise integer
    /// meeting-tick union walked at closed-form positions — no stepping,
    /// no horizon): collisions happen exactly on ticks 10..=39 (group
    /// sizes 2..10) and leave precisely 504 survivors; a raw no-removal
    /// ticking census shows coincidence slots on the same last tick 39.
    #[test]
    fn real_input_part_two() {
        let path = format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"));
        let txt = std::fs::read_to_string(path).expect("reads served input");
        assert_eq!(part_two(&txt), Some(504));
        let ids = resolve_collisions(&parse_particles(&txt).expect("parses")).unwrap();
        assert_eq!(ids.len(), 504);
        assert!(ids.windows(2).all(|w| w[0] < w[1]), "sorted original order");
    }

    /// The Part-Two example listing, pinned verbatim from the live page's
    /// first frame (number-line art stripped; spacing kept: note `< 3,0,0>`
    /// vs `<-6,0,0>`).
    const STATEMENT_P2_EXAMPLE: &str = "p=<-6,0,0>, v=< 3,0,0>, a=< 0,0,0>\np=<-4,0,0>, v=< 2,0,0>, a=< 0,0,0>\np=<-2,0,0>, v=< 1,0,0>, a=< 0,0,0>\np=< 3,0,0>, v=<-1,0,0>, a=< 0,0,0>";

    /// Frames two and three of the statement walk: tick one takes everyone
    /// to -3 / -2 / -1 / 2; tick two puts particles 0, 1, 2 ON the same
    /// spot while 3 reaches 1 — the drawn `X` moment.
    #[test]
    fn statement_example_p2_frames() {
        let mut sw = parse_particles(STATEMENT_P2_EXAMPLE).expect("parses");
        for pt in &mut sw {
            tick(pt);
        }
        assert_eq!(sw.iter().map(|p| p.p[0]).collect::<Vec<_>>(), vec![-3, -2, -1, 2], "after tick 1");
        for pt in &mut sw {
            tick(pt);
        }
        assert_eq!(sw.iter().map(|p| p.p[0]).collect::<Vec<_>>(), vec![0, 0, 0, 1], "after tick 2");
    }

    /// "particles 0, 1, and 2 are simultaneously destroyed ... On the next
    /// tick, particle 3 passes through unharmed" → exactly 1 left, and it
    /// is particle 3.
    #[test]
    fn statement_example_p2_survivor() {
        let pts = parse_particles(STATEMENT_P2_EXAMPLE).expect("parses");
        assert_eq!(resolve_collisions(&pts), Ok(vec![3]));
        assert_eq!(part_two(STATEMENT_P2_EXAMPLE), Some(1));
    }

    /// Simultaneous DISTINCT groups collide independently in one tick, and a
    /// later-tick pair is removed on its own after the first dies.
    #[test]
    fn simultaneous_independent_pairs_all_removed() {
        // Both pairs reach (0,0,0) together on tick 1: one four-way group.
        let d = "p=<-1,0,0>, v=< 1,0,0>, a=<0,0,0>\np=< 1,0,0>, v=<-1,0,0>, a=<0,0,0>\n\
                 p=< 2,0,0>, v=<-1,0,0>, a=<0,0,0>\np=<-2,0,0>, v=< 1,0,0>, a=<0,0,0>";
        let pts = parse_particles(d).expect("parses");
        assert_eq!(resolve_collisions(&pts), Ok(vec![]), "one four-way group");
        // Staggered: pair A lands on the origin at tick 1, pair B only at
        // tick 2 — two removals on different ticks.
        let d3 = "p=<-1,0,0>, v=< 1,0,0>, a=<0,0,0>\np=< 1,0,0>, v=<-1,0,0>, a=<0,0,0>\n\
                  p=< 4,0,0>, v=<-2,0,0>, a=<0,0,0>\np=<-4,0,0>, v=< 2,0,0>, a=<0,0,0>";
        let pts3 = parse_particles(d3).expect("parses");
        assert_eq!(resolve_collisions(&pts3), Ok(vec![]), "tick1 removes A, tick2 removes B");
    }

    /// A clean early tick does NOT end the search: these two converge with
    /// zero acceleration and only first coincide at tick 4. Stopping at the
    /// first quiet tick would wrongly report 2.
    #[test]
    fn later_meeting_after_quiet_ticks() {
        let d = "p=<-4,0,0>, v=< 1,0,0>, a=<0,0,0>\np=< 4,0,0>, v=<-1,0,0>, a=<0,0,0>";
        let pts = parse_particles(d).expect("parses");
        assert_eq!(resolve_collisions(&pts), Ok(vec![]), "meet at tick 4");
        // Same geometry but never aligning (off by one) → both survive forever.
        let d2 = "p=<-3,0,0>, v=< 1,0,0>, a=<0,0,0>\np=< 4,0,0>, v=<-1,0,0>, a=<0,0,0>";
        let pts2 = parse_particles(d2).expect("parses");
        assert_eq!(resolve_collisions(&pts2), Ok(vec![0, 1]), "pass without landing together");
    }

    /// Accelerated approach: the pair's first (and only) coincidence falls
    /// on tick 2, BEHIND an early clean tick, through the quadratic root
    /// branch (`da ≠ 0`). Meeting-offset math pinned directly as well: from
    /// tick-1 state the relative x obeys `-3 + 2s + s(s+1)/2 = 0` whose
    /// positive integer root is `s = 1` (tick 2 absolute); from the start
    /// `-5 + s + s(s+1)/2 = 0` gives `s = 2`.
    #[test]
    fn accelerating_pair_meets_once_via_quadratic() {
        let d = "p=<-5,0,0>, v=< 1,0,0>, a=< 1,0,0>\np=<0,0,0>, v=<0,0,0>, a=<0,0,0>";
        let pts = parse_particles(d).expect("parses");
        assert_eq!(resolve_collisions(&pts), Ok(vec![]), "removed together at tick 2");
        // Positive root present, negative twin discarded.
        assert_eq!(axis_candidates(-3, 2, 1), Some([1u64].into()), "root s=1 from tick-1 state");
        assert_eq!(axis_candidates(-5, 1, 1), Some([2u64].into()), "root s=2 from start");
        // Coinciding RIGHT NOW is an illegal caller state (the certificate
        // is only consulted on clean ticks); from that state the pair just
        // drifts apart — no offset s > 0 aligns them again, so the check
        // must report no FUTURE meeting, not invent one.
        let c = "p=<0,0,0>, v=<1,0,0>, a=<0,0,0>\np=<0,0,0>, v=<0,0,0>, a=<0,0,0>";
        let pc = parse_particles(c).expect("parses");
        let alive = [true, true];
        assert!(!no_future_meeting(&pc, &alive), "diverging pair has no meeting at s>0");
        // Non-square discriminant: roots irrational, never an integer tick.
        assert_eq!(axis_candidates(-1, 1, 1), Some(HashSet::new()), "s^2+3s-2=0 has no integer roots");
    }

    /// Removed particles cannot collide again after their removal tick.
    #[test]
    fn destroyed_particles_are_inert_forever() {
        // 0 and 1 remove each other at tick 1 on the origin; 2 crosses that
        // very spot one tick LATER (y = 2 - t reaches 0 at t = 2) and must
        // pass through unharmed, drifting away forever afterwards.
        let d = "p=<-1,0,0>, v=< 1,0,0>, a=<0,0,0>\np=< 1,0,0>, v=<-1,0,0>, a=<0,0,0>\n\
                 p=< 0,2,0>, v=< 0,-1,0>, a=<0,0,0>";
        let pts = parse_particles(d).expect("parses");
        assert_eq!(resolve_collisions(&pts), Ok(vec![2]));
    }
}
