use std::{env, fs};

/// Waypoint colors in the order they repeat along the track.
const COLORS: &[u8; 6] = b"roygbv";
const N: usize = COLORS.len();
const START: usize = 0; // the robot starts on a red waypoint

/// Program as color indices into `COLORS`; whitespace is ignored.
fn parse(input: &str) -> Vec<usize> {
    input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .map(|c| {
            COLORS
                .iter()
                .position(|&color| color == c)
                .unwrap_or_else(|| panic!("invalid color: {:?}", c as char))
        })
        .collect()
}

/// Distance from `from` to the next waypoint of color `to`: always 1..=N, never 0.
fn step(from: usize, to: usize) -> usize {
    (to + N - from - 1) % N + 1
}

/// Total distance traveled running the program as written.
fn part1(program: &[usize]) -> usize {
    program
        .iter()
        .fold((START, 0), |(pos, total), &next| {
            (next, total + step(pos, next))
        })
        .1
}

/// Total distance when every move greedily uses the remaining color that goes furthest.
fn part2(program: &[usize]) -> usize {
    let mut remaining = [0usize; N];
    for &color in program {
        remaining[color] += 1;
    }

    let mut pos = START;
    let mut total = 0;
    for _ in program {
        // The color `distance` steps ahead is reached by exactly `distance`; try the longest first.
        let (distance, color) = (1..=N)
            .rev()
            .map(|distance| (distance, (pos + distance) % N))
            .find(|&(_, color)| remaining[color] > 0)
            .expect("one instruction is left per iteration");
        remaining[color] -= 1;
        total += distance;
        pos = color;
    }
    total
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt").to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let program = parse(&input);

    println!("Part 1: {}", part1(&program));
    println!("Part 2: {}", part2(&program));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1(&parse("obbvb")), 16);
        assert_eq!(part1(&parse("roygbv")), 11);
        assert_eq!(part1(&parse("vbgyor")), 30);
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2(&parse("rybryb")), 32);
        assert_eq!(part2(&parse("vrvbvg")), 33);
        assert_eq!(part2(&parse("groovyyoyo")), 55);
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
    }

    #[test]
    fn part2_matches_its_rearranged_program() {
        // The puzzle's rearrangements, run as written, must give the same totals.
        assert_eq!(part1(&parse("rrbbyy")), 32);
        assert_eq!(part1(&parse("rvvvbg")), 33);
    }
}
