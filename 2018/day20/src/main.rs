use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;

/// Regex AST in an arena: Alt lists alternative Sequences, Seq lists steps
/// and nested groups. Empty alternatives are allowed (an empty Seq).
#[derive(Clone)]
enum Node {
    Alt(Vec<usize>),
    Seq(Vec<Item>),
}

#[derive(Clone, Copy)]
enum Item {
    Step(Direction),
    Group(usize), // index of an Alt node
}

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    /// Delta in doubled room coordinates (rooms sit on even coordinates).
    fn delta(self) -> (i64, i64) {
        match self {
            Direction::North => (0, -2),
            Direction::South => (0, 2),
            Direction::East => (2, 0),
            Direction::West => (-2, 0),
        }
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    arena: Vec<Node>,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn bump(&mut self) -> char {
        let c = self.chars[self.pos];
        self.pos += 1;
        c
    }
    /// alt := seq ('|' seq)*
    fn parse_alt(&mut self) -> usize {
        let mut branches = vec![self.parse_seq()];
        while self.peek() == Some('|') {
            self.bump();
            branches.push(self.parse_seq());
        }
        self.arena.push(Node::Alt(branches));
        self.arena.len() - 1
    }
    /// seq := (step | group)* — possibly empty
    fn parse_seq(&mut self) -> usize {
        let mut items = Vec::new();
        loop {
            match self.peek() {
                Some('N') => {
                    self.bump();
                    items.push(Item::Step(Direction::North))
                }
                Some('S') => {
                    self.bump();
                    items.push(Item::Step(Direction::South))
                }
                Some('E') => {
                    self.bump();
                    items.push(Item::Step(Direction::East))
                }
                Some('W') => {
                    self.bump();
                    items.push(Item::Step(Direction::West))
                }
                Some('(') => {
                    self.bump();
                    let g = self.parse_alt();
                    assert_eq!(self.bump(), ')', "unbalanced parenthesis");
                    items.push(Item::Group(g));
                }
                _ => break,
            }
        }
        self.arena.push(Node::Seq(items));
        self.arena.len() - 1
    }
}

/// Parses `^...$` into the root Alt node id plus its arena.
fn parse(regex: &str) -> (usize, Vec<Node>) {
    let s = regex.trim();
    assert!(s.starts_with('^') && s.ends_with('$'), "regex anchors missing");
    let mut p = Parser {
        chars: s[1..s.len() - 1].chars().collect(),
        pos: 0,
        arena: Vec::new(),
    };
    let root = p.parse_alt();
    assert_eq!(p.pos, p.chars.len(), "trailing garbage in regex");
    (root, p.arena)
}

/// Normalized key for the door between two rooms.
fn door_key(a: (i64, i64), b: (i64, i64)) -> ((i64, i64), (i64, i64)) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

struct Facility {
    doors: HashSet<((i64, i64), (i64, i64))>,
    rooms: HashSet<(i64, i64)>,
}

/// Walks every route the regex matches from (0, 0), recording each door
/// crossed and each room stood in. Re-visiting the same (node, room) pair is
/// skipped: its continuation is identical to the first visit's.
fn map_routes(root: usize, arena: &[Node]) -> Facility {
    let mut fac = Facility {
        doors: HashSet::new(),
        rooms: HashSet::new(),
    };
    fac.rooms.insert((0, 0));
    let mut visited: HashSet<(usize, i64, i64)> = HashSet::new();
    walk(root, 0, 0, arena, &mut fac, &mut visited);
    fac
}

fn walk(
    node: usize,
    x: i64,
    y: i64,
    arena: &[Node],
    fac: &mut Facility,
    visited: &mut HashSet<(usize, i64, i64)>,
) {
    if !visited.insert((node, x, y)) {
        return;
    }
    match &arena[node] {
        Node::Alt(branches) => {
            for &b in branches {
                walk(b, x, y, arena, fac, visited);
            }
        }
        Node::Seq(items) => {
            let mut cx = x;
            let mut cy = y;
            for &item in items {
                match item {
                    Item::Step(d) => {
                        let (dx, dy) = d.delta();
                        let nx = cx + dx;
                        let ny = cy + dy;
                        fac.doors.insert(door_key((cx, cy), (nx, ny)));
                        fac.rooms.insert((nx, ny));
                        cx = nx;
                        cy = ny;
                    }
                    Item::Group(g) => walk(g, cx, cy, arena, fac, visited),
                }
            }
        }
    }
}

/// BFS over the door graph from the start room: shortest-path door count
/// for every room in the facility.
fn room_distances(fac: &Facility) -> HashMap<(i64, i64), usize> {
    let mut adj: HashMap<(i64, i64), Vec<(i64, i64)>> = HashMap::new();
    for &(a, b) in &fac.doors {
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }
    let start = (0, 0);
    let mut dist: HashMap<(i64, i64), usize> = HashMap::new();
    dist.insert(start, 0);
    let mut queue = VecDeque::new();
    queue.push_back(start);
    while let Some(room) = queue.pop_front() {
        let d = dist[&room];
        for &nb in adj.get(&room).into_iter().flatten() {
            if !dist.contains_key(&nb) {
                dist.insert(nb, d + 1);
                queue.push_back(nb);
            }
        }
    }
    assert_eq!(dist.len(), fac.rooms.len(), "door graph misses rooms");
    dist
}

fn solve(regex: &str) -> (usize, usize) {
    let (root, arena) = parse(regex);
    let fac = map_routes(root, &arena);
    let dist = room_distances(&fac);
    let part_a = *dist.values().max().unwrap();
    // Part Two counts rooms whose shortest path passes through at least 1000
    // doors, per the statement's wording.
    let part_b = dist.values().filter(|&&d| d >= 1000).count();
    (part_a, part_b)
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
    let (a, b) = solve(&input);
    println!("Part A (furthest room, doors): {}", a);
    println!("Part B (rooms at least 1000 doors away): {}", b);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All five statement examples with their pinned furthest-room answers.
    #[test]
    fn statement_examples() {
        assert_eq!(solve("^WNE$").0, 3);
        assert_eq!(solve("^ENWWW(NEEE|SSE(EE|N))$").0, 10);
        assert_eq!(solve("^ENNWSWW(NEWS|)SSSEEN(WNSE|)EE(SWEN|)NNN$").0, 18);
        assert_eq!(
            solve("^ESSWWN(E|NNENN(EESS(WNSE|)SSS|WWWSSSSE(SW|NNNE)))$").0,
            23
        );
        assert_eq!(
            solve("^WSSEESWWWNW(S|NENNEEEENN(ESSSSW(NWSW|SSEN)|WSWWN(E|WWS(E|SS))))$")
                .0,
            31
        );
    }

    #[test]
    fn real_input_shape() {
        let input = load_input();
        let (root, arena) = parse(&input);
        let fac = map_routes(root, &arena);
        assert!(fac.rooms.contains(&(0, 0)));
        assert!(fac.doors.len() > 100, "implausibly few doors");
    }
}