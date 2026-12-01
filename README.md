# Rusty Martian Robots

## Intro

This is a Rust implementation of the Martian Robots tech challenge. I wrote the [original commit](https://github.com/nnseenain/rusty-martian-robots/blob/df570df/src/main.rs) fully by hand, with the idea of then using an agent as a pair programmer to discuss any bugs, how to fix them and possible enhancements. You can [see everything that changed since](https://github.com/nnseenain/rusty-martian-robots/compare/df570df...main), one commit at a time.

### Why Rust?

I was tempted to use TypeScript, but when a problem involves type safe parsing and a lot of error handling, I feel Rust is better suited and more elegant, especially when utilising third party crates and macros. For example, a single `#[display("{x} {y} {orientation}")]` attribute turns a line like `1 1 E` into a typed struct.

### Why hand coding?

Like many people, I use agentic development at work every day now. This is a straightforward, small scoped problem. And honestly? I thought it would be fun to pretend it's 2023 and get lost in a flow state writing code by hand. More importantly though, it means I can explain every line of code, from the original to what's changed since, and why.

## Getting started

### Prerequisites

A recent stable Rust toolchain (the crate uses the 2024 edition, so Rust 1.85 or later). Install it with [rustup](https://rustup.rs) if you don't have it.

### Run

From the repo root (`cargo run` builds it first):

```bash
cargo run -- tests/data/sample.txt
```

The program takes one argument: a path to an input file in the format described in the brief. It prints one line per robot to stdout:

```
1 1 E
3 3 N LOST
2 3 S
```

If the input is invalid, it prints an error with the line number to stderr, prints nothing to stdout, and exits with code 1:

```
Error: line 4: expected a robot position, like "1 1 E", found "3 2 X"
```

### Test

```bash
cargo test
```

Unit tests live alongside the code in each module (`robot.rs`, `world.rs`, `parse.rs`). `tests/cli.rs` runs the compiled binary against `tests/data/` to check its output, error messages and exit codes.

### Layout

```
src/
  main.rs    command line: reads the file, prints the result or the error
  parse.rs   reads the input and runs each robot in turn
  world.rs   the grid, scents, and running a robot's instructions
  robot.rs   orientation, instructions, and how a robot moves
  error.rs   every error, with a line number for problems in the input
tests/
  cli.rs     runs the real binary
  data/      the sample from the brief, and a malformed input
```

## Crates

I used derive macros from three widely used crates to avoid boilerplate I'd otherwise write by hand:

- [parse-display](https://crates.io/crates/parse-display): parses the grid and robot position lines straight into typed structs from a format string.
- [strum](https://crates.io/crates/strum): parses the `Orientation` and `Instruction` enums from their letters (and prints `Orientation` back), with no match arms to write by hand.
- [thiserror](https://crates.io/crates/thiserror): gives each variant of the error enum its own message, so every input error explains itself with a line number.

## Assumptions

- **Robots can share a grid point.** The spec doesn't say what happens when a robot moves onto another robot's position. I considered the moving robot "nudging" the other one along (which needs recursion, since that robot could nudge another), or simply being blocked, but kept it simple and let robots share a point. In a real team I'd raise this with a PM first.
- **A robot starting off the grid is LOST, without leaving a scent.** It never actually left the grid, so an error would also make sense, and again I'd normally ask. A coordinate above 50, though, is an error: the spec says that isn't possible.
- **Layout is forgiving, content is strict.** The sample has no stray whitespace or blank lines, but human written input easily does, so extra spaces, tabs and blank lines between robots are accepted: intent matters more than policing an accidental space. Spaces inside an instruction string, unknown letters, lowercase and malformed lines are still errors, with the line number.

## Key decisions and trade-offs

- **An enum with exhaustive matching for instructions.** Extensibility was the first thing I considered on reading the spec. Any new variant added to `Instruction` has to be handled in the instruction `match`, or the code won't compile. I deliberately left out a `T` (turn around) instruction: it's simple to add, but I didn't want it to interfere with your test cases, and it's a good example to build together in person.
- **`u8` coordinates.** Coordinates are 0 to 50 and never negative, so parsing rejects negative and oversized values for free, and an explicit check enforces the 50 limit.
- **Storing every robot.** Only final positions are output, so one robot reused for each input would have been enough. I kept them all so they can be queried for future features, like the rendered grid below. The cost is memory that grows with the number of robots.

## Working with the AI

Claude Opus 5.5 was my pair programmer and ChatGPT Sol 6.2 an independent reviewer.

- Claude caught a crash my sample run missed: scents were stored in a grid indexed the wrong way round, so any grid that wasn't square could panic. It's fixed, with regression tests.
- Both Claude and ChatGPT suggested dropping parse-display and strum. I kept them and normalised whitespace before parsing instead.
- Claude also caught a trailing space on every robot that wasn't lost (which would fail an exact output check), and a blank line silently dropping every robot after it.
- ChatGPT suggested `i16` coordinates for simpler arithmetic. I kept `u8` for the free validation.
- Claude suggested separating where a robot moves from what happens at the edge, so the scent rule lives in one place instead of four, which also makes new movement commands easy to add.
- My original instinct to reject coordinates above 50, which Claude first argued against, turned out to be right.

## With more time

- **A rendered grid** of every robot and scent, and a step by step replay of each robot turning and moving: in React for a full stack version, or in the terminal.
- **Diagonal movement:** four more orientations, and the compiler points to every `match` that needs them.
- **Saving state** (robots and scents) to a file, so new input can carry on from an existing world.
- **Several input files** in one run (sharing one world or not: another question for a PM).
- **Very large input:** cap how much of a line is read before the 100 character check, and print each robot's result as it finishes if partial output is acceptable.
