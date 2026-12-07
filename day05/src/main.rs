use std::collections::HashSet;
use std::{env, fs};

/// Part 1 allows at most this many button presses.
const PART1_PRESSES: usize = 3;
/// Part 2: the screen shows at most this many digits.
const SCREEN_DIGITS: u32 = 4;
/// Largest value the Part 2 screen can show (`9999`).
const SCREEN_MAX: u64 = 10u64.pow(SCREEN_DIGITS) - 1;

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

/// Reads screen digits back as a number; `None` if it does not fit in a `u64`.
fn parse_screen(digits: &str) -> Option<u64> {
    digits.parse().ok()
}

/// The value `button` computes from `value`, or `None` if it does not fit in a `u64`.
fn press(value: u64, button: &Button) -> Option<u64> {
    match button {
        Button::Append(a) if value == 0 => parse_screen(a),
        Button::Append(a) => parse_screen(&format!("{value}{a}")),
        Button::Mul(a) => value.checked_mul(*a),
        Button::Div(a) => Some(value / a),
        Button::Replace(from, to) => parse_screen(&value.to_string().replace(from.as_str(), to)),
        Button::Oct => parse_screen(&format!("{value:o}")),
        Button::Bksp => Some(value / 10),
    }
}

/// The screen after pressing `button`. With a `max_value`, a result above it leaves the screen
/// unchanged; without one, a result too large for a `u64` is a hard error.
fn step(value: u64, button: &Button, max_value: Option<u64>) -> u64 {
    match (press(value, button), max_value) {
        (Some(next), Some(max)) if next > max => value,
        (Some(next), _) => next,
        (None, Some(_)) => value,
        (None, None) => panic!("screen value too large: {value} after {button:?}"),
    }
}

/// Every value reachable from `0`, breadth-first by press count. `max_presses: None` runs until no
/// new value appears, which terminates when `max_value` bounds the screen.
fn reachable(
    buttons: &[Button],
    max_presses: Option<usize>,
    max_value: Option<u64>,
) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    let mut presses = 0;
    while !frontier.is_empty() && max_presses.is_none_or(|max| presses < max) {
        frontier = frontier
            .iter()
            .flat_map(|&value| buttons.iter().map(move |b| step(value, b, max_value)))
            .filter(|&next| seen.insert(next))
            .collect();
        presses += 1;
    }
    seen
}

/// At most three presses, unlimited screen.
fn part1(buttons: &[Button]) -> u64 {
    reachable(buttons, Some(PART1_PRESSES), None).iter().sum()
}

/// Any number of presses, four-digit screen.
fn part2(buttons: &[Button]) -> u64 {
    reachable(buttons, None, Some(SCREEN_MAX)).iter().sum()
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt").to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let buttons = parse(&input);

    println!("Part 1: {}", part1(&buttons));
    println!("Part 2: {}", part2(&buttons));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn button_rules() {
        let b = |s| parse_button(s);
        let press = |v, b: &Button| press(v, b).unwrap();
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
        let mut values: Vec<u64> = reachable(&parse(EXAMPLE), Some(PART1_PRESSES), None)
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

    #[test]
    fn screen_limit() {
        let double = parse_button("[*2]");
        assert_eq!(step(4096, &double, Some(SCREEN_MAX)), 8192);
        assert_eq!(step(8192, &double, Some(SCREEN_MAX)), 8192);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 35332647);
    }
}
