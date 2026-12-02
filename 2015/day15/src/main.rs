use std::fs;

/// Total teaspoons of ingredients per cookie, from the puzzle statement.
const TOTAL_TSP: i64 = 100;

/// Exact calorie total required for Part Two, from the puzzle statement.
const CALORIES_TARGET: i64 = 500;

struct Ingredient {
    name: String,
    capacity: i64,
    durability: i64,
    flavor: i64,
    texture: i64,
    calories: i64,
}

/// Parse lines of the form
/// `<Name>: capacity <c>, durability <d>, flavor <f>, texture <t>, calories <cal>`
fn parse_lines(input: &str) -> Result<Vec<Ingredient>, String> {
    let keys = ["capacity", "durability", "flavor", "texture", "calories"];
    let mut out = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        // Tokens: Name:, key value, key value, ... (5 pairs) → 1 + 10 tokens.
        if w.len() != 11 || !w[0].ends_with(':') {
            return Err(format!("unexpected line: {line}"));
        }
        for (i, key) in keys.iter().enumerate() {
            if w[1 + i * 2] != *key {
                return Err(format!("expected property {key}, got: {line}"));
            }
        }
        let mut vals = [0i64; 5];
        for i in 0..5 {
            vals[i] = w[2 + i * 2]
                .trim_end_matches(',')
                .parse::<i64>()
                .map_err(|_| format!("bad number on line: {line}"))?;
        }
        out.push(Ingredient {
            name: w[0][..w[0].len() - 1].to_string(),
            capacity: vals[0],
            durability: vals[1],
            flavor: vals[2],
            texture: vals[3],
            calories: vals[4],
        });
    }
    if out.is_empty() {
        return Err("no ingredients parsed".into());
    }
    Ok(out)
}

/// Property sums [capacity, durability, flavor, texture, calories] for one mix.
fn mix_properties(ing: &[Ingredient], amounts: &[i64]) -> [i64; 5] {
    let mut sum = [0i64; 5];
    for (g, a) in ing.iter().zip(amounts) {
        sum[0] += g.capacity * a;
        sum[1] += g.durability * a;
        sum[2] += g.flavor * a;
        sum[3] += g.texture * a;
        sum[4] += g.calories * a;
    }
    sum
}

/// Cookie score: each non-calorie property clamped at zero, multiplied together.
fn score(props: [i64; 5]) -> i64 {
    let clamped: [i64; 4] = [
        props[0].max(0),
        props[1].max(0),
        props[2].max(0),
        props[3].max(0),
    ];
    clamped[0] * clamped[1] * clamped[2] * clamped[3]
}

/// Highest-scoring cookie over every whole-teaspoon mix totaling 100. When
/// `calories_target` is Some, only mixes with that exact calorie total count.
fn best_cookie(ing: &[Ingredient], calories_target: Option<i64>) -> i64 {
    let n = ing.len();
    let mut amounts = vec![0i64; n];
    let mut best: Option<i64> = None;
    explore(0, TOTAL_TSP, ing, &mut amounts, calories_target, &mut best);
    best.unwrap_or(0)
}

/// Depth-first enumeration of all integer compositions of `remaining` across
/// ingredients `index..n`; the last ingredient takes whatever is left.
fn explore(
    index: usize,
    remaining: i64,
    ing: &[Ingredient],
    amounts: &mut Vec<i64>,
    calories_target: Option<i64>,
    best: &mut Option<i64>,
) {
    let n = ing.len();
    if index + 1 == n {
        amounts[index] = remaining;
        let props = mix_properties(ing, amounts);
        if calories_target.map_or(true, |t| props[4] == t) {
            let s = score(props);
            *best = Some(best.map_or(s, |b| b.max(s)));
        }
        return;
    }
    for a in 0..=remaining {
        amounts[index] = a;
        explore(index + 1, remaining - a, ing, amounts, calories_target, best);
    }
}

fn load_input() -> String {
    let candidates = [
        std::path::PathBuf::from("input.txt"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt"),
    ];
    for path in candidates {
        if path.is_file() {
            return fs::read_to_string(path).expect("failed to read input.txt");
        }
    }
    panic!("input.txt not found next to cwd or crate root");
}

fn main() {
    let input = load_input();
    let ing = parse_lines(&input).expect("invalid puzzle input");
    println!(
        "Part A (highest-scoring cookie over {} tsp) : {}",
        TOTAL_TSP,
        best_cookie(&ing, None)
    );
    println!(
        "Part B (highest-scoring {}-calorie cookie over {} tsp) : {}",
        CALORIES_TARGET,
        TOTAL_TSP,
        best_cookie(&ing, Some(CALORIES_TARGET))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // Example straight from the live puzzle statement.
    const STATEMENT_EXAMPLE: &str = "\
Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8
Cinnamon: capacity 2, durability 3, flavor -2, texture -1, calories 3";

    #[test]
    fn parses_statement_example() {
        let ing = parse_lines(STATEMENT_EXAMPLE).unwrap();
        assert_eq!(ing.len(), 2);
        let [b, c] = [&ing[0], &ing[1]];
        assert_eq!(b.name, "Butterscotch");
        assert_eq!((b.capacity, b.durability, b.flavor, b.texture, b.calories), (-1, -2, 6, 3, 8));
        assert_eq!(c.name, "Cinnamon");
        assert_eq!((c.capacity, c.durability, c.flavor, c.texture, c.calories), (2, 3, -2, -1, 3));
    }

    #[test]
    fn statement_mix_44_56_properties_and_score() {
        // Statement: 44 butterscotch + 56 cinnamon gives capacity 68,
        // durability 80, flavor 152, texture 76; 68*80*152*76 = 62842880.
        let ing = parse_lines(STATEMENT_EXAMPLE).unwrap();
        let props = mix_properties(&ing, &[44, 56]);
        assert_eq!(props, [68, 80, 152, 76, 520]);
        assert_eq!(score(props), 62_842_880);
    }

    #[test]
    fn statement_best_overall_score() {
        // Statement: the 44/56 split "happens to be the best score possible
        // given these ingredients."
        let ing = parse_lines(STATEMENT_EXAMPLE).unwrap();
        assert_eq!(best_cookie(&ing, None), 62_842_880);
    }

    #[test]
    fn negative_property_clamps_to_zero() {
        // All-negative cookie: every property clamps to 0, so the product is
        // 0 ("causing the whole score to multiply to zero").
        let ing = parse_lines("\nMud: capacity -5, durability -4, flavor -3, texture -2, calories 1\n").unwrap();
        assert_eq!(mix_properties(&ing, &[100]), [-500, -400, -300, -200, 100]);
        assert_eq!(score(mix_properties(&ing, &[100])), 0);
        assert_eq!(best_cookie(&ing, None), 0);
    }

    #[test]
    fn part_two_exact_500_calories_in_statement_example() {
        // By hand: exactly 500 calories with two ingredients forces
        // 8b + 3c = 500 with b + c = 100 → b = 40, c = 60. That mix gives
        // capacity 80, durability 100, flavor 120, texture 60 →
        // 80*100*120*60 = 57_600_000, the only valid mix.
        let ing = parse_lines(STATEMENT_EXAMPLE).unwrap();
        assert_eq!(best_cookie(&ing, Some(500)), 57_600_000);
    }
}