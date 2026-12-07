use std::collections::HashSet;
use std::{env, fs};

/// Part 1 allows at most this many button presses.
const PART1_PRESSES: usize = 3;

/// One microwave button. Digit strings are kept as text because the screen works on digits.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    /// `[A]`: append the digits of `A` (replacing a lone `0`).
    Append(String),
    /// `[*A]`
    Mul(u64),
    /// `[/A]`, rounded down.
    Div(u64),
    /// `[A->B]`: replace every `A` in the decimal digits with `B`.
    Replace(String, String),
    /// `[oct]`: show the octal digits as a decimal number.
    Oct,
    /// `[bksp]`: drop the last digit (a single digit becomes `0`).
    Bksp,
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn parse_number(s: &str, label: &str) -> u64 {
    s.parse()
        .unwrap_or_else(|_| panic!("invalid number {s:?} in button {label:?}"))
}

fn parse_button(label: &str) -> Button {
    let inner = label
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or_else(|| panic!("invalid button: {label:?}"));
    match inner {
        "oct" => Button::Oct,
        "bksp" => Button::Bksp,
        _ if is_digits(inner) => Button::Append(inner.to_string()),
        _ => {
            if let Some(n) = inner.strip_prefix('*') {
                Button::Mul(parse_number(n, label))
            } else if let Some(n) = inner.strip_prefix('/') {
                match parse_number(n, label) {
                    0 => panic!("division by zero in button {label:?}"),
                    d => Button::Div(d),
                }
            } else if let Some((from, to)) = inner.split_once("->")
                && is_digits(from)
                && is_digits(to)
            {
                Button::Replace(from.to_string(), to.to_string())
            } else {
                panic!("invalid button: {label:?}")
            }
        }
    }
}

/// Buttons are whitespace-separated `[...]` labels, on one or more lines.
fn parse(input: &str) -> Vec<Button> {
    input.split_whitespace().map(parse_button).collect()
}

fn parse_screen(digits: &str) -> u64 {
    digits
        .parse()
        .unwrap_or_else(|_| panic!("screen value too large: {digits}"))
}

/// The displayed value after pressing `button` on a screen showing `value`.
fn press(value: u64, button: &Button) -> u64 {
    match button {
        Button::Append(a) if value == 0 => parse_screen(a),
        Button::Append(a) => parse_screen(&format!("{value}{a}")),
        Button::Mul(a) => value
            .checked_mul(*a)
            .unwrap_or_else(|| panic!("screen value too large: {value} * {a}")),
        Button::Div(a) => value / a,
        Button::Replace(from, to) => parse_screen(&value.to_string().replace(from.as_str(), to)),
        Button::Oct => parse_screen(&format!("{value:o}")),
        Button::Bksp => value / 10,
    }
}

/// Every value reachable from `0` with at most `presses` button presses (breadth-first by press count).
fn reachable(buttons: &[Button], presses: usize) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..presses {
        frontier = frontier
            .iter()
            .flat_map(|&value| buttons.iter().map(move |b| press(value, b)))
            .filter(|&next| seen.insert(next))
            .collect();
    }
    seen
}

fn part1(buttons: &[Button]) -> u64 {
    reachable(buttons, PART1_PRESSES).iter().sum()
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt").to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let buttons = parse(&input);

    println!("Part 1: {}", part1(&buttons));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn button_rules() {
        let b = |s| parse_button(s);
        assert_eq!(press(0, &b("[3]")), 3);
        assert_eq!(press(3, &b("[3]")), 33);
        assert_eq!(press(0, &b("[*11]")), 0);
        assert_eq!(press(123, &b("[*11]")), 1353);
        assert_eq!(press(118, &b("[/7]")), 16);
        assert_eq!(press(16, &b("[/7]")), 2);
        assert_eq!(press(101, &b("[1->8]")), 808);
        assert_eq!(press(0, &b("[0->8]")), 8);
        assert_eq!(press(123, &b("[oct]")), 173);
        assert_eq!(press(173, &b("[oct]")), 255);
        assert_eq!(press(26, &b("[bksp]")), 2);
        assert_eq!(press(2, &b("[bksp]")), 0);
        assert_eq!(press(0, &b("[bksp]")), 0);
    }

    #[test]
    fn part1_reachable_set() {
        let mut values: Vec<u64> = reachable(&parse(EXAMPLE), PART1_PRESSES)
            .into_iter()
            .collect();
        values.sort_unstable();
        let expected = [
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
        ];
        assert_eq!(values, expected);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 4268);
    }
}
