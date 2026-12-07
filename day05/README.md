# Day 5: Rhythmic Factory

## Problem

A fancy microwave screen starts at `0`. Buttons: `[A]` appends digits (a lone `0` is replaced), `[*A]` multiplies,
`[/A]` divides rounding down, `[A->B]` replaces every `A` in the digits with `B`, `[oct]` shows the octal digits
as a decimal number, `[bksp]` drops the last digit (a single digit becomes `0`).

- **Part 1:** sum every distinct value reachable with at most three presses (`0` counts).

Example: buttons `[9] [*9] [/2] [1->9] [oct] [bksp]` reach 22 values (`0, 1, 2, 4, 5, 8, 9, 11, …, 999`), sum
`4268`.

## Solution

1. `parse` reads whitespace-separated `[...]` labels into a `Button` enum. Unknown labels, non-digit operands and
   `[/0]` panic with the label.
2. `press` applies one button. Append, replace and `oct` work on the decimal digit string and parse it back, so
   leading zeros left by a replacement (e.g. `10` with `[1->0]`) collapse naturally. Overflow panics instead of
   wrapping.
3. `reachable` is a breadth-first search by press count: each round presses every button on the values first seen
   in the previous round, keeping only new values. A value seen earlier was already expanded with at least as many
   presses left, so nothing is lost.
4. **Part 1** sums `reachable(buttons, 3)`.

With `b` buttons and `k` presses there are at most `b^k` states (`9^3 = 729` here), so it runs instantly.

## Answers

| Part | How | Answer |
|---|---|---|
| 1 | BFS over screen values, 3 presses, distinct values summed | `23691` |
