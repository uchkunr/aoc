use std::{env, fs};

const COLORS: &[u8] = b"roygbv";
const UNKNOWN: u8 = b'?';

/// One barcode per line; whitespace and empty lines are ignored.
fn parse(input: &str) -> Vec<&[u8]> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            if let Some(bad) = line.bytes().find(|&b| b != UNKNOWN && !COLORS.contains(&b)) {
                panic!("invalid barcode color {:?} in {line:?}", bad as char);
            }
            line.as_bytes()
        })
        .collect()
}

/// Whether repeating some `period`-long instruction list can produce `barcode`:
/// every position with the same index mod `period` must agree on its known color.
fn fits(barcode: &[u8], period: usize) -> bool {
    let mut slots = vec![UNKNOWN; period];
    barcode
        .iter()
        .enumerate()
        .filter(|&(_, &color)| color != UNKNOWN)
        .all(|(i, &color)| {
            let slot = &mut slots[i % period];
            if *slot == UNKNOWN {
                *slot = color;
            }
            *slot == color
        })
}

/// Fewest instructions that reprint `barcode`. A period equal to the length always fits.
fn min_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&period| fits(barcode, period))
        .expect("a non-empty barcode fits its own length")
}

fn part1(barcodes: &[&[u8]]) -> usize {
    barcodes.iter().map(|b| min_instructions(b)).sum()
}

/// The lines are really one barcode split by stray newlines.
fn part2(barcodes: &[&[u8]]) -> usize {
    min_instructions(&barcodes.concat())
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt").to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let barcodes = parse(&input);

    println!("Part 1: {}", part1(&barcodes));
    println!("Part 2: {}", part2(&barcodes));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";

    #[test]
    fn part1_each_barcode() {
        let expected = [3, 2, 5, 4, 1, 1];
        for (barcode, want) in parse(EXAMPLE).into_iter().zip(expected) {
            assert_eq!(
                min_instructions(barcode),
                want,
                "{}",
                String::from_utf8_lossy(barcode)
            );
        }
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 16);
    }

    #[test]
    fn part2_example() {
        let document = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(part2(&parse(document)), 16);
    }
}
