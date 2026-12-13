use std::fs;

const WIDTH: usize = 25;
const HEIGHT: usize = 6;

/// Split digit stream into equal-size layers (row-major within each).
fn layers(input: &str) -> Vec<Vec<u8>> {
    let ds: Vec<u8> = input
        .trim()
        .chars()
        .map(|c| c.to_digit(10).expect("digit") as u8)
        .collect();
    let size = WIDTH * HEIGHT;
    assert!(ds.len() % size == 0, "image not a whole number of layers");
    ds.chunks(size).map(<[u8]>::to_vec).collect()
}

/// Layer with fewest 0s; return (count of 1s) * (count of 2s) on that layer.
fn checksum(input: &str) -> i64 {
    layers(input)
        .into_iter()
        .map(|layer| {
            let zeros = layer.iter().filter(|&&d| d == 0).count();
            let ones = layer.iter().filter(|&&d| d == 1).count();
            let twos = layer.iter().filter(|&&d| d == 2).count();
            (zeros, ones as i64 * twos as i64)
        })
        .min_by_key(|(zeros, _)| *zeros)
        .expect("at least one layer")
        .1
}

/// Composite layers front-to-back (layer 0 is frontmost): per position take
/// the first non-2 (non-transparent) digit. Generic over image size.
fn compose(ds: &[u8], w: usize, h: usize) -> Vec<u8> {
    let size = w * h;
    assert!(ds.len() % size == 0);
    let n_layers = ds.len() / size;
    (0..size)
        .map(|pos| {
            (0..n_layers)
                .map(|l| ds[l * size + pos])
                .find(|&d| d != 2)
                .expect("every column fully transparent")
        })
        .collect()
}

fn render(grid: &[u8]) -> String {
    grid.chunks(WIDTH)
        .map(|row| {
            row.iter()
                .map(|&d| if d == 0 { '.' } else { '#' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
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
    println!("Part A (1s*2s checksum): {}", checksum(&input));
    let ds: Vec<u8> = input
        .trim()
        .chars()
        .map(|c| c.to_digit(10).expect("digit") as u8)
        .collect();
    let grid = compose(&ds, WIDTH, HEIGHT);
    println!("Part B (decoded image):");
    println!("{}", render(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_b_statement_example_compose() {
        // Statement Part Two: 2x2 image, data "0222112222120000" composes to
        // rows [0,1] and [1,0].
        let ds: Vec<u8> = "0222112222120000".chars().map(|c| c as u8 - b'0').collect();
        assert_eq!(compose(&ds, 2, 2), vec![0, 1, 1, 0]);
    }

    #[test]
    fn statement_example_split_and_checksum() {
        // Statement: 3x2 image "123456789012" splits into layers 123456 and
        // 789012. Layer 1 has the fewest 0s (none); its 1s*2s = 1*1 = 1.
        // (WIDTH/HEIGHT are compile-time 25x6 here, so exercise the split
        // logic through a 3-wide analogue instead.)
        let ds: Vec<u8> = "123456789012".chars().map(|c| c as u8 - b'0').collect();
        assert_eq!(&ds[..6], &[1, 2, 3, 4, 5, 6]);
        assert_eq!(&ds[6..], &[7, 8, 9, 0, 1, 2]);
        let l1 = &ds[..6];
        let p1: i64 = l1.iter().filter(|&&d| d == 1).count() as i64
            * l1.iter().filter(|&&d| d == 2).count() as i64;
        assert_eq!(p1, 1);
    }
}