# Day 3: Foggy Forest

## Problem

The input is a grid of trees (`#`) and ground (`.`). Count squares whose four corners are all trees.

- **Part 1:** axis-aligned squares only.

Examples: `#.#.#` / `.....` / `#.#.#` / `.....` / `#.#.#` has 5 squares (four small, one large).
A solid 5×5 block has 30.

## Solution

1. `parse` turns the map into `Vec<Vec<bool>>`. Any character other than `#` or `.` panics with the offending value.
2. Each square is counted once, from its top-left corner. For every tree at `(r, c)` and every side length `s` that
   fits in the grid, the square counts if `(r, c+s)`, `(r+s, c)` and `(r+s, c+s)` are trees too.

Time is `O(R · C · min(R, C))`. For the 141×141 input that is under 3M cell checks, so brute force is enough.
Corner lookups use `get`, so a ragged map can't index out of bounds.

## Answers

| Part | How | Answer |
|---|---|---|
| 1 | brute force over top-left corner and side length | `415` |
