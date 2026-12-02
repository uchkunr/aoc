# Day 2: Fulminating Farmland

## Problem

Waypoints repeat in the color cycle `roygbv`. The robot starts on red. Each instruction in the program
(one color per character) moves it to the very next waypoint of that color.

- **Part 1:** total distance traveled by the program as written.

Examples: `obbvb` → 16, `roygbv` → 11, `vbgyor` → 30, `vvvvvv` → 35.

## Solution

1. `parse` maps each color to its index in the cycle (`r` = 0 … `v` = 5).
2. The distance from index `from` to the next waypoint of index `to` is `(to - from - 1) mod 6 + 1`.
   It is always 1-6, never 0, so repeating the current color costs a full lap of 6.
3. **Part 1:** fold over the program, summing the steps.

Time is `O(n)` and memory is `O(1)` beyond the parsed program.
Whitespace (including CRLF) is skipped. Any other character panics with the offending value.

## Answers

| Part | How | Answer |
|---|---|---|
| 1 | sum of steps over the program | `3400` |
