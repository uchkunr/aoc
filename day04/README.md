# Day 4: Perilous Pier

## Problem

Barcodes use the colors `roygbv`, with `?` for unreadable positions. A printer repeats an instruction list until
the barcode length is reached. The answer for a barcode is the shortest list whose repetition matches every known
color (`?` matches anything).

- **Part 1:** each line is a barcode. Sum the shortest list lengths.
- **Part 2:** the newlines were noise: all lines joined form one barcode. Shortest list length for it.

Examples: Part 1 - `rgbrgbrgbr` → 3, `?rv` → 2, `o??v???y` → 5, `??bg?v??` → 4, `??b?????` → 1, `???` → 1,
total 16. Part 2 - a 14-line document joins into one barcode that needs 16 instructions.

## Solution

1. `parse` keeps each line as bytes. Any character outside `roygbv?` panics with the line it came from.
2. An instruction list of length `p` works iff, for every residue `i mod p`, all known colors at those positions
   agree. `fits` checks this in one pass, remembering the first known color per slot, and stops at the first
   conflict.
3. `min_instructions` tries `p = 1, 2, …` and returns the first that fits. `p = len` always fits, so there is
   always an answer, and an all-`?` barcode gives 1.
4. **Part 1** sums `min_instructions` over the lines. **Part 2** runs it once on `barcodes.concat()`.

The worst case is `O(n²)` per barcode. In Part 2, `n = 20000` and the answer is `p = 1605`, but most periods fail
within the first few positions, so the release binary runs both parts in about 25 ms.

## Answers

| Part | How | Answer |
|---|---|---|
| 1 | smallest consistent period per line, summed | `8029` |
| 2 | smallest consistent period of all lines joined | `1605` |
