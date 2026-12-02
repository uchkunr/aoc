# Day 2: Fulminating Farmland

## Problem

Waypoints repeat in the color cycle `roygbv`. The robot starts on red. Each instruction in the program
(one color per character) moves it to the very next waypoint of that color.

- **Part 1:** total distance traveled by the program as written.
- **Part 2:** rearrange the program greedily: each move uses the remaining color that travels furthest. Total distance.

Examples: Part 1 - `obbvb` → 16, `roygbv` → 11, `vbgyor` → 30, `vvvvvv` → 35.
Part 2 - `rybryb` → 32 (`rrbbyy`), `vrvbvg` → 33, `groovyyoyo` → 55, `roygbvroygbvroygbv` → 103.

## Solution

1. `parse` maps each color to its index in the cycle (`r` = 0 … `v` = 5). Both parts share it.
2. The distance from index `from` to the next waypoint of index `to` is `(to - from - 1) mod 6 + 1`.
   It is always 1-6, never 0, so repeating the current color costs a full lap of 6.
3. **Part 1:** fold over the program, summing the steps.
4. **Part 2:** keep a count per color. At each move, try distances 6, 5, … 1. The color `d` steps ahead is
   reached in exactly `d`, so the first color still available gives the longest move. Each distance maps to
   exactly one color, so there are no ties.

Both parts take `O(n)` time. Part 2 does at most 6 checks per move and keeps 6 counters.
Whitespace (including CRLF) is skipped. Any other character panics with the offending value.

## Answers

| Part | How | Answer |
|---|---|---|
| 1 | sum of steps over the program | `3400` |
| 2 | greedy longest move from the remaining colors | `5599` |
