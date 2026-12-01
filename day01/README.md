# Day 1: Dusty Shed

## Problem

The input has one container ID per line.

- **Part 1:** multiply together the three most frequent IDs.

Example: counts are `43`/`57` (6), `76` (4), `78` (3), `45` (2), `55` (1).
Part 1 → `57 × 43 × 76 = 186276`.

## Solution

1. `rank` counts each ID with a `HashMap<u64, usize>` in one pass.
2. It sorts by count, highest first. Equal counts are ordered by ID, so the output does not depend on `HashMap` order.
3. Part 1 multiplies the first three IDs.

Time is `O(n + u log u)` and memory is `O(u)`, where `u` is the number of distinct IDs. With large `u`, `select_nth_unstable_by` or a size-3 heap would bring time down to `O(n + u)`. That isn't needed here.

**Ties:** the pick is only well-defined if the 3rd ID's count differs from the 4th. `warn_on_ties` reports a tie to `stderr`. In this input the boundary is clean: the top three appear 7, 6 and 6 times, the next ID 5 times.

## Answers

| Part | IDs | Answer |
|---|---|---|
| 1 | `514 × 181 × 551` | `51261734` |
