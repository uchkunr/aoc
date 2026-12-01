# Advent of Code - Rust

Solutions in Rust, one Cargo project per day. Each day has its own README with the problem, approach,
complexity and answers.

| Day | Puzzle | Approach |
|---|---|---|
| [01](day01/README.md) | Dusty Shed | Frequency count, top-3 / bottom-3 by count |

## Running

Puzzle inputs are not committed. Put yours at `dayNN/input.txt`, then:

```
cd day01
cargo run --release              # reads input.txt next to Cargo.toml
cargo run --release -- other.txt # or pass a path
cargo test                       # puzzle examples
```

Each day prints `Part 1: …` and `Part 2: …`. Requires Rust (edition 2024).
