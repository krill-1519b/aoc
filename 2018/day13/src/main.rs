use std::env;
use std::fs;

/// Directions indexed 0=N, 1=E, 2=S, 3=W (clockwise).
const DR: [i32; 4] = [-1, 0, 1, 0];
const DC: [i32; 4] = [0, 1, 0, -1];

#[derive(Clone, Copy, Debug)]
struct Cart {
    row: i32,
    col: i32,
    /// 0=N, 1=E, 2=S, 3=W.
    dir: usize,
    /// Turn cycle position: 0 = next left, 1 = next straight, 2 = next right.
    turn: u8,
}

/// Parses the track map; cart glyphs are replaced by the straight track
/// underneath ('^'/'v' → '|', '<'/'>' → '-').
fn parse(input: &str) -> (Vec<Vec<char>>, Vec<Cart>) {
    let mut grid: Vec<Vec<char>> = Vec::new();
    let mut carts = Vec::new();
    for (r, line) in input.lines().enumerate() {
        let mut row = Vec::new();
        for (c, ch) in line.chars().enumerate() {
            match ch {
                '^' => {
                    row.push('|');
                    carts.push(Cart { row: r as i32, col: c as i32, dir: 0, turn: 0 });
                }
                'v' => {
                    row.push('|');
                    carts.push(Cart { row: r as i32, col: c as i32, dir: 2, turn: 0 });
                }
                '<' => {
                    row.push('-');
                    carts.push(Cart { row: r as i32, col: c as i32, dir: 3, turn: 0 });
                }
                '>' => {
                    row.push('-');
                    carts.push(Cart { row: r as i32, col: c as i32, dir: 1, turn: 0 });
                }
                _ => row.push(ch),
            }
        }
        grid.push(row);
    }
    (grid, carts)
}

/// Runs ticks until two carts share a cell; returns the crash location as
/// (x = column, y = row). Carts act top-to-bottom, then left-to-right; each
/// move steps one cell. Curves ('/' and '\') deflect the cart's heading on
/// entry; arriving on '+' applies the cart's next turn (left, straight,
/// right, repeating) for its onward travel.
fn first_crash(grid: &[Vec<char>], carts: &mut Vec<Cart>) -> (i32, i32) {
    const MAX_TICKS: u64 = 10_000_000;
    for tick in 0..MAX_TICKS {
        let mut order: Vec<usize> = (0..carts.len()).collect();
        order.sort_by_key(|&i| (carts[i].row, carts[i].col));
        for &ci in &order {
            let cart = &mut carts[ci];
            let nr = cart.row + DR[cart.dir];
            let nc = cart.col + DC[cart.dir];
            assert!(
                (nr as usize) < grid.len() && (nc as usize) < grid[nr as usize].len(),
                "tick {}: cart {} left the map at {},{}",
                tick, ci, nr, nc
            );
            let mut dir = cart.dir;
            match grid[nr as usize][nc as usize] {
                '+' => {
                    // Turn cycle per arrival: left, straight, right, repeat.
                    dir = match cart.turn {
                        0 => (dir + 3) % 4, // left
                        1 => dir,           // straight
                        _ => (dir + 1) % 4, // right
                    };
                    cart.turn = (cart.turn + 1) % 3;
                }
                '/' => dir ^= 1,   // N<->E, S<->W
                '\\' => dir = 3 - dir, // N<->W, E<->S
                _ => {}
            }
            cart.dir = dir;
            cart.row = nr;
            cart.col = nc;
            for &cj in order.iter() {
                if cj != ci && carts[cj].row == nr && carts[cj].col == nc {
                    return (nc, nr);
                }
            }
        }
    }
    panic!("no crash within {} ticks", MAX_TICKS);
}

/// Crash-and-remove simulation (Part Two mechanics): whenever two carts
/// share a cell, both are removed instantly and the tick continues with
/// the remaining carts. Returns the survivor's final position
/// (x = column, y = row) at the end of the first tick where exactly one
/// cart remains, plus the number of crashes that occurred.
fn last_cart(grid: &[Vec<char>], carts: &[Cart]) -> ((i32, i32), usize) {
    const MAX_TICKS: u64 = 10_000_000;
    let mut carts = carts.to_vec();
    let mut alive = vec![true; carts.len()];
    let mut crashes = 0usize;
    for tick in 0..MAX_TICKS {
        let mut order: Vec<usize> = (0..carts.len()).filter(|&i| alive[i]).collect();
        order.sort_by_key(|&i| (carts[i].row, carts[i].col));
        for &ci in &order {
            if !alive[ci] {
                continue;
            }
            let cart = &mut carts[ci];
            let nr = cart.row + DR[cart.dir];
            let nc = cart.col + DC[cart.dir];
            assert!(
                (nr as usize) < grid.len() && (nc as usize) < grid[nr as usize].len(),
                "tick {}: cart {} left the map at {},{}",
                tick, ci, nr, nc
            );
            let mut dir = cart.dir;
            match grid[nr as usize][nc as usize] {
                '+' => {
                    dir = match cart.turn {
                        0 => (dir + 3) % 4, // left
                        1 => dir,           // straight
                        _ => (dir + 1) % 4, // right
                    };
                    cart.turn = (cart.turn + 1) % 3;
                }
                '/' => dir ^= 1,       // N<->E, S<->W
                '\\' => dir = 3 - dir, // N<->W, E<->S
                _ => {}
            }
            cart.dir = dir;
            cart.row = nr;
            cart.col = nc;
            for &cj in order.iter() {
                if cj != ci && alive[cj] && carts[cj].row == nr && carts[cj].col == nc {
                    alive[ci] = false;
                    alive[cj] = false;
                    crashes += 1;
                    break;
                }
            }
        }
        let remaining: Vec<usize> = (0..carts.len()).filter(|&i| alive[i]).collect();
        if remaining.len() == 1 {
            let c = &carts[remaining[0]];
            return ((c.col, c.row), crashes);
        }
        assert!(!remaining.is_empty(), "every cart crashed out at tick {}", tick);
    }
    panic!("no resolution within {} ticks", MAX_TICKS);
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
    let (grid, carts) = parse(&input);
    let (x, y) = {
        let mut carts = carts.clone();
        first_crash(&grid, &mut carts)
    };
    println!("Part A (first crash X,Y): {},{}", x, y);
    let ((lx, ly), crashes) = last_cart(&grid, &carts);
    println!("Part B (last cart X,Y): {},{} after {} crashes", lx, ly, crashes);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Statement's long example, first board (extracted verbatim from the
    /// live day page). Its first crash is pinned by the statement at 7,3.
    const LONG_EXAMPLE: &str = "/->-\\        
|   |  /----\\
| /-+--+-\\  |
| | |  | v  |
\\-+-/  \\-+--/
  \\------/   ";

    #[test]
    fn long_example_first_crash() {
        // Board 1 holds exactly two carts: '>' at (0,2) and 'v' at (3,7).
        // (Board 2 of the sequence shows '/-->', proving '>' is a cart.)
        let (grid, mut carts) = parse(LONG_EXAMPLE);
        assert_eq!(carts.len(), 2);
        assert_eq!(first_crash(&grid, &mut carts), (7, 3));
    }

    /// The statement narrates: "suppose there are two carts on a straight
    /// track… the first cart moves down, then the second cart moves up —
    /// right into the first cart, colliding with it!" Reproduced minimally:
    /// facing carts two cells apart crash on the second tick, one cell
    /// below the top cart's start. (The full eight-glyph board printed in
    /// the statement is decorative — it contains no connecting track at
    /// all, so its X cannot arise from any mechanics; see day notes.)
    const PROSE_TWOCART: &str = "v
|
|
^
|";

    #[test]
    fn prose_twocart_crashes_on_second_tick() {
        let (grid, mut carts) = parse(PROSE_TWOCART);
        assert_eq!(carts.len(), 2);
        assert_eq!(first_crash(&grid, &mut carts), (0, 2));
    }

    /// Statement's Part Two example board (entities decoded from the live
    /// page): nine carts; after four crashes one cart remains, and the
    /// statement pins its end-of-tick location at 6,4.
    const PART2_EXAMPLE: &str = "/>-<\\  
|   |  
| /<+\\
| | | v
\\>+<\\/ |
  |   ^
  \\<->/";

    #[test]
    fn part2_example_last_cart() {
        let (grid, carts) = parse(PART2_EXAMPLE);
        assert_eq!(carts.len(), 9);
        let ((x, y), crashes) = last_cart(&grid, &carts);
        assert_eq!(crashes, 4);
        assert_eq!((x, y), (6, 4));
    }

    #[test]
    fn real_input_shape() {
        let input = load_input();
        let (grid, carts) = parse(&input);
        assert!(!grid.is_empty());
        assert!(carts.len() >= 2, "need at least two carts to crash");
        // Every cart glyph sat on a straight track character.
        for line in input.lines() {
            for ch in line.chars() {
                assert!(
                    "^v<>".contains(ch) || matches!(ch, '+' | '/' | '-' | '|' | '\\' | ' '),
                    "odd char {:?}", ch
                );
            }
        }
    }
}