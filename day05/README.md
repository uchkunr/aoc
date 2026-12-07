# Day 5: Rhythmic Factory

## Problem

A fancy microwave screen starts at `0`. Buttons: `[A]` appends digits (a lone `0` is replaced), `[*A]` multiplies,
`[/A]` divides rounding down, `[A->B]` replaces every `A` in the digits with `B`, `[oct]` shows the octal digits
as a decimal number, `[bksp]` drops the last digit (a single digit becomes `0`).

- **Part 1:** sum every distinct value reachable with at most three presses (`0` counts).
- **Part 2:** any number of presses, but the screen shows at most four digits: a press whose result would exceed
  `9999` does nothing. Sum every distinct reachable value.

Example: buttons `[9] [*9] [/2] [1->9] [oct] [bksp]`. Part 1 reaches 22 values (`0, 1, 2, 4, 5, 8, 9, 11, …,
999`), sum `4268`. Part 2 sum `35332647`.

## Solution

1. `parse` reads whitespace-separated `[...]` labels into a `Button` enum. Unknown labels, non-digit operands and
   `[/0]` panic with the label.
2. `press` computes one button's result, or `None` if it does not fit in a `u64`. Append, replace and `oct` work on
   the decimal digit string and parse it back, so leading zeros left by a replacement (e.g. `10` with `[1->0]`)
   collapse naturally.
3. `step` applies the screen rule: with a cap, a result above it (or past `u64`) leaves the value unchanged.
   Without a cap, overflow panics instead of wrapping.
4. `reachable(buttons, max_presses, max_value)` is a breadth-first search by press count: each round presses every
   button on the values first seen in the previous round, keeping only new values. A value seen earlier was
   already expanded with at least as many presses left, so nothing is lost.
5. **Part 1** sums `reachable(buttons, Some(3), None)`. **Part 2** sums `reachable(buttons, None, Some(9999))`,
   which runs until no new value appears.

Part 1 visits at most `b^3` states for `b` buttons (`9^3 = 729` here). Part 2 visits at most the `10^4` values
`0..=9999`, each expanded once, so `O(10^4 * b)` presses. Both run instantly. Note: with neither limit the search
would not terminate, so that combination is never used.

## Answers

| Part | How | Answer |
|---|---|---|
| 1 | BFS over screen values, 3 presses, distinct values summed | `23691` |
| 2 | BFS to a fixed point on a four-digit screen, distinct values summed | `41317490` |
