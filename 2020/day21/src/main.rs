use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;

struct Food {
    ingredients: Vec<String>,
    allergens: Vec<String>,
}

fn parse(input: &str) -> Vec<Food> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let (ings, algs) = line.split_once(" (contains ").unwrap();
            let allergens = algs.trim_end_matches(')').split(", ").map(String::from).collect();
            Food {
                ingredients: ings.split(' ').map(String::from).collect(),
                allergens,
            }
        })
        .collect()
}

/// For each allergen, the set of ingredients that could contain it:
/// an ingredient is a candidate iff it appears in every food listing that allergen.
fn candidates(foods: &[Food]) -> HashMap<String, HashSet<String>> {
    let mut cand: HashMap<String, HashSet<String>> = HashMap::new();
    for food in foods {
        for alg in &food.allergens {
            let set = food.ingredients.iter().cloned().collect::<HashSet<_>>();
            cand.entry(alg.clone())
                .and_modify(|existing| {
                    existing.retain(|i| set.contains(i));
                })
                .or_insert(set);
        }
    }
    cand
}

/// Part A: total occurrences of ingredients that cannot contain any allergen.
fn safe_count(foods: &[Food]) -> usize {
    let cand = candidates(foods);
    let allergenic: HashSet<&String> = cand.values().flatten().collect();
    foods
        .iter()
        .flat_map(|f| &f.ingredients)
        .filter(|i| !allergenic.contains(*i))
        .count()
}

/// Resolve each allergen to its unique ingredient by iteratively removing
/// pinned ingredients from the candidate sets of the other allergens.
fn resolve(cand: &HashMap<String, HashSet<String>>) -> BTreeSet<(String, String)> {
    let mut cand = cand.clone();
    let mut out: BTreeSet<(String, String)> = BTreeSet::new();
    loop {
        // Pin every allergen with exactly one candidate.
        let pinned: Vec<(String, String)> = cand
            .iter()
            .filter(|(_, set)| set.len() == 1)
            .map(|(alg, set)| (alg.clone(), set.iter().next().unwrap().clone()))
            .collect();
        if pinned.is_empty() {
            break;
        }
        for (alg, ing) in &pinned {
            out.insert((alg.clone(), ing.clone()));
            cand.remove(alg);
            for set in cand.values_mut() {
                set.remove(ing);
            }
        }
    }
    for (alg, set) in &cand {
        assert_eq!(set.len(), 1, "allergen {alg} not uniquely determined");
        out.insert((alg.clone(), set.iter().next().unwrap().clone()));
    }
    out
}

/// Part B: canonical dangerous ingredient list — ingredients of each allergen,
/// allergens sorted by name, joined with commas.
fn canonical_list(foods: &[Food]) -> String {
    resolve(&candidates(foods))
        .iter()
        .map(|(_, ing)| ing.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let foods = parse(&input);
    println!("Part A (safe ingredient count) : {}", safe_count(&foods));
    println!("Part B (canonical list) : {}", canonical_list(&foods));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
mxmxvkd kfcds sqjhc nhms (contains dairy, fish)
trh fvjkl sbzzf mxmxvkd (contains dairy)
sqjhc fvjkl (contains soy)
sqjhc mxmxvkd sbzzf (contains fish)
";

    #[test]
    fn part_a_example() {
        let foods = parse(EXAMPLE);
        assert_eq!(safe_count(&foods), 5);
    }

    #[test]
    fn part_b_example() {
        // Statement (Part Two): mxmxvkd,sqjhc,fvjkl
        let foods = parse(EXAMPLE);
        assert_eq!(canonical_list(&foods), "mxmxvkd,sqjhc,fvjkl");
    }
}