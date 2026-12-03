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

fn is_tree(grid: &Grid, x: i64, y: i64) -> bool {
    let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
        return false;
    };
    grid.get(y).and_then(|row| row.get(x)) == Some(&true)
}

/// Number of squares whose four corners are all trees.
///
/// A square is identified by a corner `p` and the edge vector `(dx, dy)` leading to the next
/// corner. Of a square's four edge vectors (each a 90° rotation of the previous), exactly one has
/// `dx > 0 && dy >= 0`, so restricting to that quadrant counts every square exactly once.
/// Axis-aligned squares are the ones with `dy == 0`.
///
/// Runs over ordered pairs of trees: `O(T²)`, about 2.9M pairs for this input.
fn count_squares(grid: &Grid, allow_rotation: bool) -> usize {
    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &tree)| tree)
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect();

    let mut count = 0;
    for &(px, py) in &trees {
        for &(qx, qy) in &trees {
            let (dx, dy) = (qx - px, qy - py);
            if dx <= 0 || dy < 0 || (!allow_rotation && dy != 0) {
                continue;
            }
            // Rotating (dx, dy) by 90° gives (-dy, dx); add it to both ends of the edge.
            if is_tree(grid, qx - dy, qy + dx) && is_tree(grid, px - dy, py + dx) {
                count += 1;
            }
        }
    }
    count
}

fn part1(grid: &Grid) -> usize {
    count_squares(grid, false)
}

fn part2(grid: &Grid) -> usize {
    count_squares(grid, true)
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt").to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let grid = parse(&input);

    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {}", part2(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis_aligned(rows: &[&str]) -> usize {
        part1(&parse(&rows.join("\n")))
    }

    fn any_rotation(rows: &[&str]) -> usize {
        part2(&parse(&rows.join("\n")))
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

    #[test]
    fn part2_one_square() {
        assert_eq!(
            any_rotation(&["#...#", ".....", ".....", ".....", "#...#"]),
            1
        );
        assert_eq!(
            any_rotation(&[".#...", "....#", ".....", "#....", "...#."]),
            1
        );
        assert_eq!(
            any_rotation(&["..#..", ".....", "#...#", ".....", "..#.."]),
            1
        );
        assert_eq!(
            any_rotation(&[
                "....#..", ".......", "#......", ".......", "......#", ".......", "..#...."
            ]),
            1
        );
    }

    #[test]
    fn part2_six_squares() {
        assert_eq!(
            any_rotation(&[
                "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#"
            ]),
            6
        );
        assert_eq!(
            any_rotation(&[
                "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#.."
            ]),
            6
        );
    }

    #[test]
    fn part2_many_squares() {
        assert_eq!(
            any_rotation(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"]),
            5
        );
        assert_eq!(any_rotation(&["#######"; 7]), 196);
    }
}
