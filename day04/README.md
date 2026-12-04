# Day 4: Perilous Pier

## Problem

Barcodes use the colors `roygbv`, with `?` for unreadable positions. A printer repeats an instruction list until
the barcode length is reached. The answer for a barcode is the shortest list whose repetition matches every known
color (`?` matches anything).

- **Part 1:** each line is a barcode. Sum the shortest list lengths.

Example: `rgbrgbrgbr` → 3, `?rv` → 2, `o??v???y` → 5, `??bg?v??` → 4, `??b?????` → 1, `???` → 1. Total 16.

## Solution

1. `parse` keeps each line as bytes. Any character outside `roygbv?` panics with the line it came from.
2. An instruction list of length `p` works iff, for every residue `i mod p`, all known colors at those positions
   agree. `fits` checks this in one pass, remembering the first known color per slot, and stops at the first
   conflict.
3. `min_instructions` tries `p = 1, 2, …` and returns the first that fits. `p = len` always fits, so there is
   always an answer, and an all-`?` barcode gives 1.

Each barcode takes `O(n²)` in the worst case. Barcodes here are at most 8 colors long, so 4021 lines are instant.

## Answers

| Part | How | Answer |
|---|---|---|
| 1 | smallest consistent period per line, summed | `8029` |
