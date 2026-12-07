use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

/// Reduced fraction with positive denominator. Bounds are measured per input:
/// for any AoC-sized instruction set the values stay far inside i64, but every
/// operation goes through i128 intermediates and refuses to shrink-loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rat {
    n: i64,
    d: i64,
}

impl Rat {
    const fn int(v: i64) -> Self {
        Rat { n: v, d: 1 }
    }

    fn zero() -> Self {
        Rat::int(0)
    }

    fn gcd_u(a: i128, b: i128) -> i128 {
        debug_assert!(a > i128::MIN && b > i128::MIN, "abs would wrap");
        let mut a = if a < 0 { -a } else { a };
        let mut b = if b < 0 { -b } else { b };
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a.max(1)
    }

    fn norm(n: i128, d: i128) -> Self {
        assert_ne!(d, 0, "division by zero");
        let (mut n, mut d) = (n, d);
        if d < 0 {
            n = -n;
            d = -d;
        }
        if n == 0 {
            return Rat::int(0);
        }
        let g = Self::gcd_u(n, d);
        Rat {
            n: (n / g)
                .try_into()
                .expect("rational numerator out of i64 range"),
            d: (d / g)
                .try_into()
                .expect("rational denominator out of i64 range"),
        }
    }

    #[allow(dead_code)] // exercised by the test-suite cross-checks
    fn add(self, o: Self) -> Self {
        let g = Self::gcd_u(self.d.into(), o.d.into());
        Self::norm(
            (self.n as i128) * (o.d as i128 / g) + (o.n as i128) * (self.d as i128 / g),
            (self.d as i128 / g) * (o.d as i128),
        )
    }

    fn sub(self, o: Self) -> Self {
        let g = Self::gcd_u(self.d.into(), o.d.into());
        Self::norm(
            (self.n as i128) * (o.d as i128 / g) - (o.n as i128) * (self.d as i128 / g),
            (self.d as i128 / g) * (o.d as i128),
        )
    }

    fn mul(self, o: Self) -> Self {
        let g1 = Self::gcd_u(self.n.into(), o.d.into());
        let g2 = Self::gcd_u(o.n.into(), self.d.into());
        Self::norm(
            (self.n as i128 / g1) * (o.n as i128 / g2),
            (self.d as i128 / g2) * (o.d as i128 / g1),
        )
    }

    fn div(self, o: Self) -> Self {
        assert_ne!(o.n, 0, "division by zero");
        let g1 = Self::gcd_u(self.n.into(), o.n.into());
        let g2 = Self::gcd_u(o.d.into(), self.d.into());
        Self::norm(
            (self.n as i128 / g1) * (o.d as i128 / g2),
            (self.d as i128 / g2) * (o.n as i128 / g1),
        )
    }

    fn is_zero(&self) -> bool {
        self.n == 0
    }
}

/// One linear equation over the location coordinates, per axis:
/// sum(coef_i * var_i) = c.
#[derive(Debug, Clone)]
struct Row {
    terms: Vec<(usize, i64)>,
    cx: i64,
    cy: i64,
}

struct Parsed {
    names: Vec<String>,
    rows: Vec<Row>,
}

fn check_name(tok: &str) -> String {
    assert!(
        !tok.is_empty() && tok.bytes().all(|b| b.is_ascii_uppercase()),
        "bad location name {tok:?}"
    );
    tok.to_string()
}

/// Parse a signed decimal that may carry an explicit '+' (+17, -161, 3).
fn parse_offset(tok: &str) -> i64 {
    let digits = tok.strip_prefix('+').unwrap_or(tok);
    digits
        .parse::<i64>()
        .unwrap_or_else(|_| panic!("bad offset {tok:?}"))
}

fn parse_input(input: &str) -> Parsed {
    let mut names: Vec<String> = Vec::new();
    let mut idx: HashMap<String, usize> = HashMap::new();
    let mut id = |nm: &str| -> usize {
        if let Some(&i) = idx.get(nm) {
            return i;
        }
        let v = check_name(nm);
        idx.insert(v.clone(), names.len());
        names.push(v);
        names.len() - 1
    };

    let mut rows = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (head, rest) = line.split_once(" is ").unwrap_or_else(|| {
            panic!("line without 'is': {line:?}")
        });
        let head = id(head.trim());
        if let Some(tail) = rest.strip_prefix("at ") {
            let (sx, sy) = tail.split_once(',').expect("'at' needs x,y");
            rows.push(Row {
                terms: vec![(head, 1)],
                cx: sx.trim().parse().expect("bad x in 'at'"),
                cy: sy.trim().parse().expect("bad y in 'at'"),
            });
        } else if let Some(tail) = rest.strip_prefix("between ") {
            let (mid, right) = tail.split_once(" and ").expect("'between' needs 'and'");
            let a = id(mid.trim());
            let b = id(right.trim());
            // z is exactly halfway: 2z = a + b
            rows.push(Row {
                terms: vec![(head, 2), (a, -1), (b, -1)],
                cx: 0,
                cy: 0,
            });
        } else {
            let (offs, src) = rest.rsplit_once(" from ").expect("unrecognised line");
            let (sx, sy) = offs.split_once(',').expect("offset needs x,y");
            rows.push(Row {
                terms: vec![(head, 1), (id(src.trim()), -1)],
                cx: parse_offset(sx.trim()),
                cy: parse_offset(sy.trim()),
            });
        }
    }
    Parsed { names, rows }
}

/// Determination status of one coordinate of one location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cell {
    /// Uniquely determined (possibly fractional, e.g. halves from midpoints).
    Fixed(Rat),
    /// The instructions contradict each other for this component.
    Conflict,
    /// Depends on one or more undetermined degrees of freedom.
    Indeterminate,
}

struct Parent {
    p: Vec<usize>,
}

impl Parent {
    fn new(n: usize) -> Self {
        Parent { p: (0..n).collect() }
    }
    fn find(&mut self, mut x: usize) -> usize {
        let mut r = x;
        while self.p[r] != r {
            r = self.p[r];
        }
        while self.p[x] != r {
            let nx = self.p[x];
            self.p[x] = r;
            x = nx;
        }
        r
    }
    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.p[rb] = ra;
        }
    }
}

struct CompResult {
    /// Local column order of pivot rows (ascending local index).
    pivots: Vec<usize>,
    /// Fully reduced matrix, one row per pivot, width = local vars + 1.
    mat: Vec<Vec<Rat>>,
    /// Consistency of the constant column in the leftover (all-zero) rows.
    consistent: bool,
}

/// Runs Gauss-Jordan elimination for one coordinate over one connected
/// component of the instruction graph.
fn solve_component(members: &[usize], rows: &[&Row], axis: usize) -> CompResult {
    let n = members.len();
    let pos: HashMap<usize, usize> = members.iter().enumerate().map(|(i, &g)| (g, i)).collect();
    let mut mat: Vec<Vec<Rat>> = Vec::new();
    for row in rows {
        if row.terms.is_empty() {
            continue;
        }
        let mut mr = vec![Rat::zero(); n + 1];
        for &(g, c) in &row.terms {
            mr[pos[&g]] = Rat::int(c);
        }
        mr[n] = Rat::int(if axis == 0 { row.cx } else { row.cy });
        mat.push(mr);
    }

    let mut pivots = Vec::new();
    let mut r = 0usize;
    for c in 0..n {
        if r == mat.len() {
            break;
        }
        let mut p = None;
        for (i, row) in mat.iter().enumerate().skip(r) {
            if !row[c].is_zero() {
                p = Some(i);
                break;
            }
        }
        let Some(p) = p else { continue };
        mat.swap(r, p);
        let pivot = mat[r][c];
        for j in c..=n {
            mat[r][j] = mat[r][j].div(pivot);
        }
        let pivrow: Vec<Rat> = mat[r].clone();
        for (i, row) in mat.iter_mut().enumerate() {
            if i == r {
                continue;
            }
            let f = row[c];
            if f.is_zero() {
                continue;
            }
            for j in c..=n {
                row[j] = row[j].sub(f.mul(pivrow[j]));
            }
        }
        pivots.push(c);
        r += 1;
    }

    let consistent = mat.iter().skip(r).all(|row| {
        let nonzero_coeff = row[..n].iter().any(|v| !v.is_zero());
        nonzero_coeff || row[n].is_zero()
    });
    CompResult {
        pivots,
        mat,
        consistent,
    }
}

/// Resolves every named location from the instructions. Independent groups
/// ("extra unrelated instructions") are solved as separate linear systems;
/// a coordinate is `Fixed` exactly when its pivot row carries no coefficient
/// on an unpivotted (free) variable. The heavy Gauss-Jordan pass runs at most
/// once per component per axis and its per-name results are cached.
struct Locator {
    parsed: Parsed,
    roots: Vec<usize>,
    members: Vec<Vec<usize>>,
    row_root: Vec<usize>,
    cells_x: Vec<Vec<Cell>>,
    cells_y: Vec<Vec<Cell>>,
}

impl Locator {
    fn new(input: &str) -> Self {
        let parsed = parse_input(input);
        let mut uf = Parent::new(parsed.names.len());
        for row in &parsed.rows {
            let mut first = None;
            for &(g, _) in &row.terms {
                match first {
                    None => first = Some(g),
                    Some(f) => uf.union(f, g),
                }
            }
        }
        // Canonicalise union-find roots to dense ids in first-seen order.
        let mut canon: HashMap<usize, usize> = HashMap::new();
        let mut roots = vec![0usize; parsed.names.len()];
        for v in 0..parsed.names.len() {
            let root = uf.find(v);
            let r = match canon.get(&root) {
                Some(&r) => r,
                None => {
                    let r = canon.len();
                    canon.insert(root, r);
                    r
                }
            };
            roots[v] = r;
        }
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); canon.len()];
        for v in 0..parsed.names.len() {
            members[roots[v]].push(v);
        }
        let row_root: Vec<usize> = parsed
            .rows
            .iter()
            .map(|row| roots[row.terms.first().expect("empty row").0])
            .collect();

        Locator {
            parsed,
            roots,
            members,
            row_root,
            cells_x: vec![Vec::new(); canon.len()],
            cells_y: vec![Vec::new(); canon.len()],
        }
    }

    /// Coordinates of the named location when unique; None on conflict,
    /// indetermination, or (defensively) non-integral coordinates.
    fn integer_coords(&mut self, name: &str) -> Option<(i64, i64)> {
        let (x, y) = (self.coord(name, 0), self.coord(name, 1));
        match (x, y) {
            (Cell::Fixed(rx), Cell::Fixed(ry)) if rx.d == 1 && ry.d == 1 => {
                Some((rx.n, ry.n))
            }
            _ => None,
        }
    }

    // Test-suite accessors (the binary itself only needs integer_coords).
    #[allow(dead_code)]
    fn name_count(&self) -> usize {
        self.parsed.names.len()
    }

    #[allow(dead_code)]
    fn row_count(&self) -> usize {
        self.parsed.rows.len()
    }

    #[allow(dead_code)]
    fn component_count(&self) -> usize {
        self.members.len()
    }

    /// Determination status of one coordinate of one location.
    fn coord(&mut self, name: &str, axis: usize) -> Cell {
        let v = self
            .parsed
            .names
            .iter()
            .position(|n| n == name)
            .unwrap_or_else(|| panic!("unknown location {name:?}"));
        let comp = self.roots[v];
        let pos_in_comp = self.members[comp].iter().position(|&g| g == v).expect("member lookup");
        let cells = self.component_cells(comp, axis);
        cells[pos_in_comp]
    }

    fn component_cells(&mut self, comp: usize, axis: usize) -> &[Cell] {
        let slot = if axis == 0 {
            &mut self.cells_x[comp]
        } else {
            &mut self.cells_y[comp]
        };
        if slot.is_empty() {
            let comp_rows: Vec<&Row> = self
                .parsed
                .rows
                .iter()
                .enumerate()
                .filter(|(ri, _)| self.row_root[*ri] == comp)
                .map(|(_, row)| row)
                .collect();
            let res = solve_component(&self.members[comp], &comp_rows, axis);
            let m = self.members[comp].len();
            let mut out = vec![Cell::Indeterminate; m];
            if !res.consistent {
                for c in out.iter_mut() {
                    *c = Cell::Conflict;
                }
            } else {
                // `free[c]` means local column c holds no pivot row; free
                // entries are therefore already excluded below.
                let free: Vec<bool> = (0..m).map(|j| !res.pivots.contains(&j)).collect();
                for (ri, &col) in res.pivots.iter().enumerate() {
                    let deps_on_free =
                        (0..m).any(|j| free[j] && !res.mat[ri][j].is_zero());
                    out[col] = if deps_on_free {
                        Cell::Indeterminate
                    } else {
                        Cell::Fixed(res.mat[ri][m])
                    };
                }
            }
            *slot = out;
        }
        slot
    }

    /// Number of locations with a determinate (non-conflicting, non-indeterminate)
    /// coordinate on BOTH axes, regardless of integrality.
    #[allow(dead_code)]
    fn both_axes_determined(&mut self) -> usize {
        let names: Vec<String> = self.parsed.names.clone();
        names
            .iter()
            .filter(|n| {
                matches!(self.coord(n.as_str(), 0), Cell::Fixed(_))
                    && matches!(self.coord(n.as_str(), 1), Cell::Fixed(_))
            })
            .count()
    }
}

fn load_input() -> String {
    for base in [PathBuf::from("."), PathBuf::from(env!("CARGO_MANIFEST_DIR"))] {
        let path = base.join("input.txt");
        if let Ok(s) = fs::read_to_string(&path) {
            return s;
        }
    }
    eprintln!("error: no input.txt found (looked in cwd and manifest dir)");
    std::process::exit(1);
}

fn main() {
    let input = load_input();
    let mut loc = Locator::new(&input);
    match loc.integer_coords("SHOVEL") {
        Some((x, y)) => println!("Part A (coordinates of the SHOVEL): {x},{y}"),
        None => {
            eprintln!("error: the SHOVEL location is not determined by these instructions");
            std::process::exit(1);
        }
    }
    // Part Two: the barrel was buried under a giant X — report where X sits.
    match loc.integer_coords("X") {
        Some((x, y)) => println!("Part B (coordinates of the X): {x},{y}"),
        None => {
            eprintln!("error: the X location is not determined by these instructions");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn statement_example_shovel_position() {
        let mut loc = Locator::new(EXAMPLE);
        assert_eq!(loc.integer_coords("SHOVEL"), Some((10_185, 13_797)));
    }

    #[test]
    fn statement_walkthrough_intermediates() {
        // Every hand-computed stop on the statement's own derivation chain.
        let mut loc = Locator::new(EXAMPLE);
        assert_eq!(loc.integer_coords("A"), Some((10_606, 13_707)));
        assert_eq!(loc.integer_coords("B"), Some((10_623, 13_546)));
        assert_eq!(loc.integer_coords("D"), Some((10_501, 13_717)));
        assert_eq!(loc.integer_coords("C"), Some((10_410, 13_777)));
        assert_eq!(loc.integer_coords("E"), Some((10_379, 13_888)));
        assert_eq!(loc.integer_coords("F"), Some((9_960, 13_817)));
    }

    #[test]
    fn example_unconstrained_pair_is_indeterminate_but_shovel_is_not() {
        // G is +0,-0 from H pins G == H but anchors neither: both stay
        // indeterminate, while the shovel chain remains fully solvable.
        let mut loc = Locator::new(EXAMPLE);
        assert_eq!(loc.coord("G", 0), Cell::Indeterminate);
        assert_eq!(loc.coord("H", 1), Cell::Indeterminate);
        assert_eq!(loc.integer_coords("SHOVEL"), Some((10_185, 13_797)));
    }

    #[test]
    fn midpoint_halves_are_kept_exact() {
        let input = "P is at 0,0\nQ is at 1,0\nM is between P and Q";
        let mut loc = Locator::new(input);
        assert_eq!(loc.coord("M", 0), Cell::Fixed(Rat { n: 1, d: 2 }));
        assert_eq!(loc.coord("M", 1), Cell::Fixed(Rat::int(0)));
        assert_eq!(loc.integer_coords("M"), None);
    }

    #[test]
    fn contradictory_instructions_are_flagged() {
        let input = "A is at 1,2\nA is at 3,4";
        let mut loc = Locator::new(input);
        assert_eq!(loc.coord("A", 0), Cell::Conflict);
        assert_eq!(loc.coord("A", 1), Cell::Conflict);
        assert_eq!(loc.integer_coords("A"), None);
    }

    #[test]
    fn independent_components_do_not_leak() {
        // Two unrelated islands (no equation names a variable from both):
        // resolving one must not touch the other.
        let input = "K is at 5,6\nJ is +0,0 from K\nM is between J and K\nL is at 9,2";
        let mut loc = Locator::new(input);
        assert_eq!(loc.component_count(), 2);
        assert_eq!(loc.integer_coords("M"), Some((5, 6)));
        assert_eq!(loc.integer_coords("L"), Some((9, 2)));
    }

    #[test]
    fn part_two_location_x_hand_computed() {
        // A=2,4; B = A+(4,4) = 6,8; X halfway between A and B = 4,6.
        let input = "A is at 2,4\nB is +4,+4 from A\nX is between A and B";
        let mut loc = Locator::new(input);
        assert_eq!(loc.integer_coords("X"), Some((4, 6)));
    }

    #[test]
    fn rat_arithmetic_round_trip() {
        let a = Rat { n: 1, d: 2 };
        let b = Rat { n: 1, d: 3 };
        assert_eq!(a.add(b), Rat { n: 5, d: 6 });
        assert_eq!(b.sub(a), Rat { n: -1, d: 6 });
        assert_eq!(a.mul(b), Rat { n: 1, d: 6 });
        assert_eq!(b.div(a), Rat { n: 2, d: 3 });
        assert_eq!(Rat::int(-7).add(Rat::int(3)), Rat::int(-4));
        assert_eq!(Rat::int(0).div(Rat::int(5)), Rat::int(0));
    }

    #[test]
    fn real_input_pins_the_shovel_and_structure() {
        let input = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt"))
            .expect("day07 input.txt missing");
        let mut loc = Locator::new(&input);
        assert_eq!(loc.row_count(), 834);
        assert_eq!(loc.name_count(), 941);
        // Cross-checked against an independent big-rational Node solver AND a
        // plain adjacency-BFS: the instructions split into two unrelated
        // islands of 782 and 159 locations (the shovel chain sits on the
        // smaller one). Overall: 617 locations fix to definite values on
        // both axes (some to halves), 217 express through the 107 free
        // degrees of freedom, and the remainder stay wholly free.
        assert_eq!(loc.component_count(), 2);
        assert_eq!(loc.both_axes_determined(), 617);
        assert_eq!(loc.integer_coords("SHOVEL"), Some((16_477, 15_111)));
        // Part Two anchor: the barrel sits under the giant X.
        assert_eq!(loc.integer_coords("X"), Some((15_797, 15_050)));
        assert_eq!(loc.integer_coords("NRD"), Some((16_388, 15_366)));
        // Nearest anchor neighbour on the shovel chain: SHOVEL = NRD + (89, -255).
        let (sx, sy) = loc.integer_coords("SHOVEL").unwrap();
        let (nx, ny) = loc.integer_coords("NRD").unwrap();
        assert_eq!(((sx - nx, sy - ny)), (89, -255));
        // A genuinely half-valued midpoint in the real data stays a half.
        assert_eq!(loc.coord("BVD", 0), Cell::Fixed(Rat { n: 32_069, d: 2 }));
        assert_eq!(loc.coord("BVD", 1), Cell::Fixed(Rat { n: 30_625, d: 2 }));
        assert_eq!(loc.integer_coords("BVD"), None);
        // Far-island member riding on the island's translation degree(s).
        assert_eq!(loc.coord("GDT", 0), Cell::Indeterminate);
    }
}