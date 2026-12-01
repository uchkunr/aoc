use std::collections::HashMap;
use std::{env, fs};

const K: usize = 3;

/// `(id, count)` pairs, most frequent first; equal counts ordered by ID.
fn rank(input: &str) -> Vec<(u64, usize)> {
    let mut counts = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: u64 = line
            .parse()
            .unwrap_or_else(|_| panic!("invalid ID: {line:?}"));
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked
}

fn product_of_ids(pairs: &[(u64, usize)]) -> u64 {
    pairs.iter().map(|&(id, _)| id).product()
}

/// Product of the K most common IDs.
fn part1(ranked: &[(u64, usize)]) -> u64 {
    product_of_ids(&ranked[..K])
}

/// Product of the K least common IDs.
fn part2(ranked: &[(u64, usize)]) -> u64 {
    product_of_ids(&ranked[ranked.len() - K..])
}

/// A pick is ambiguous when its boundary count is shared by the next ID outside it.
fn warn_on_ties(ranked: &[(u64, usize)]) {
    let n = ranked.len();
    if n <= K {
        return;
    }
    if ranked[K - 1].1 == ranked[K].1 {
        eprintln!(
            "warning: part 1 is ambiguous (tie at count {})",
            ranked[K].1
        );
    }
    if ranked[n - K].1 == ranked[n - K - 1].1 {
        eprintln!(
            "warning: part 2 is ambiguous (tie at count {})",
            ranked[n - K].1
        );
    }
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt").to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    let ranked = rank(&input);
    assert!(ranked.len() >= K, "need at least {K} distinct IDs");
    warn_on_ties(&ranked);

    println!("Part 1: {}", part1(&ranked));
    println!("Part 2: {}", part2(&ranked));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&rank(EXAMPLE)), 186_276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&rank(EXAMPLE)), 193_050);
    }
}
