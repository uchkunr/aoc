use std::{env, fs};

/// Tree map: `grid[row][col]` is `true` where there is a tree.
type Grid = Vec<Vec<bool>>;

fn parse(input: &str) -> Grid {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            line.bytes()
                .map(|b| match b {
                    b'#' => true,
                    b'.' => false,
                    _ => panic!("invalid map cell: {:?}", b as char),
                })
                .collect()
        })
        .collect()
}

/// Number of axis-aligned squares whose four corners are all trees.
///
/// Every square is counted once, from its top-left corner, so it is
/// `O(rows * cols * side)`: under 3M checks for a 141×141 map.
fn part1(grid: &Grid) -> usize {
    let is_tree = |r: usize, c: usize| grid.get(r).and_then(|row| row.get(c)) == Some(&true);
    let mut count = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, _) in row.iter().enumerate().filter(|&(_, &tree)| tree) {
            count += (1..)
                .take_while(|&side| r + side < grid.len() && c + side < row.len())
                .filter(|&side| {
                    is_tree(r, c + side) && is_tree(r + side, c) && is_tree(r + side, c + side)
                })
                .count();
        }
    }
    count
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt").to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let grid = parse(&input);

    println!("Part 1: {}", part1(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis_aligned(rows: &[&str]) -> usize {
        part1(&parse(&rows.join("\n")))
    }

    #[test]
    fn part1_one_square() {
        assert_eq!(
            axis_aligned(&["#...#", ".....", ".....", ".....", "#...#"]),
            1
        );
        assert_eq!(
            axis_aligned(&[".#..#", ".....", ".....", ".#..#", "....."]),
            1
        );
        assert_eq!(
            axis_aligned(&[".....", ".....", ".##..", ".##..", "....."]),
            1
        );
        assert_eq!(
            axis_aligned(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"]),
            1
        );
    }

    #[test]
    fn part1_two_squares() {
        assert_eq!(axis_aligned(&["#..#", ".##.", ".##.", "#..#"]), 2);
        assert_eq!(
            axis_aligned(&["#...#", ".....", "..#.#", ".....", "#.#.#"]),
            2
        );
        assert_eq!(
            axis_aligned(&[
                "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#"
            ]),
            2
        );
        assert_eq!(
            axis_aligned(&[".##..", ".##.#", ".....", "#.##.", "..##."]),
            2
        );
    }

    #[test]
    fn part1_many_squares() {
        assert_eq!(
            axis_aligned(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"]),
            5
        );
        assert_eq!(axis_aligned(&["#####"; 5]), 30);
    }
}
