# Tower of Hanoi

A Rust implementation of the classic Tower of Hanoi puzzle with both recursive and iterative solutions.

## Overview

This project compares two approaches for solving the Tower of Hanoi problem:

- Recursive implementation
- Iterative implementation

Both solutions compute the minimum number of moves required to transfer disks from one peg to another.

## Project Structure

- `src/lib.rs` - module declarations
- `src/recursive.rs` - recursive solution
- `src/iterative.rs` - iterative solution
- `src/bin/recursive.rs` - CLI entry for recursive version
- `src/bin/iterative.rs` - CLI entry for iterative version
- `tests/` - unit tests for the library
- `benchmark.md` - comparison notes and complexity analysis

## Running the Project

Run the recursive binary:

```bash
cargo run --bin recursive
```

Run the iterative binary:

```bash
cargo run --bin iterative
```

## Running Tests

```bash
cargo test
```

## Benchmark Notes

The repository includes a benchmark write-up in [benchmark.md](benchmark.md) that explains the algorithmic complexity and trade-offs between the recursive and iterative approaches.
