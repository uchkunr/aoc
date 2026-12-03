# Day 3: Foggy Forest

## Problem

The input is a grid of trees (`#`) and ground (`.`). Count squares whose four corners are all trees.

- **Part 1:** axis-aligned squares only.
- **Part 2:** squares at any rotation.

Examples: a solid 5×5 block has 30 axis-aligned squares. A solid 7×7 block has 196 squares at any rotation.

## Solution

1. `parse` turns the map into `Vec<Vec<bool>>`. Any character other than `#` or `.` panics with the offending value.
2. A square is a corner `p` plus an edge vector `(dx, dy)` to the next corner. The other two corners are
   `p + (dx, dy) + (-dy, dx)` and `p + (-dy, dx)`, i.e. the edge rotated by 90°.
3. A square's four edge vectors are 90° rotations of each other, and exactly one of them has `dx > 0, dy ≥ 0`.
   Keeping only that quadrant counts every square exactly once.
4. `count_squares` loops over ordered pairs of trees `(p, q)` with `q - p` in that quadrant and checks the two
   remaining corners. Part 1 additionally requires `dy = 0`; Part 2 allows any `dy`.

Time is `O(T²)` for `T` trees: about 2.9M pairs for the 1704 trees in this input. Corner lookups are
bounds-checked, so squares sticking out of the map are simply not counted.

## Answers

| Part | How | Answer |
|---|---|---|
| 1 | tree pairs as horizontal edges (`dy = 0`) | `415` |
| 2 | tree pairs as edges at any rotation | `2553` |
