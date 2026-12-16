# Test tools

Small tools for checking a translation without trusting it. Both are original code with no dependencies beyond the Rust toolchain. They work on any project, not only this one.

| Tool | What it answers | Try it |
|---|---|---|
| [tracediff](tracediff/src/main.rs) | Where do two runs first disagree, and in which fields? | `cargo run --manifest-path tools/tracediff/Cargo.toml -- ref.txt cand.txt` |
| [plant](plant/src/main.rs) | Would my tests notice a small mistake in this file? | `cargo run --manifest-path tools/plant/Cargo.toml -- FILE -- TEST-COMMAND` |

Run each tool's tests with `cargo test --manifest-path tools/<name>/Cargo.toml`.

## tracediff

A trace has one line per tick: the tick number, then `name=value` fields.

```
# lines starting with # are comments
0 level=9 action=idle x=-6558 y=0
1 level=9 action=walk x=-6550 y=0
```

The tool refuses a trace whose ticks repeat or skip, and an empty pair is inconclusive rather than a pass. Two gaps are open as contributor tasks: it has no way to know how many ticks the experiment requested (Task 02), and when lengths differ it does not yet say which ticks are missing (Task 03). A test named `known_gap_…` documents the first gap. Remove it when you close the gap.

## plant

`plant` swaps one operator at a time, for example `<` with `<=` or `&&` with `||`, runs your test command, and puts the file back. A missed plant either shows a gap in your tests or a change that cannot alter behaviour. Either is worth writing down. Run it on a disposable copy. It keeps `FILE.plant-orig` until it finishes and refuses to start if that file already exists.

Running it on the lab:

```
caught line    5: '==' -> '!='
caught line   11: '&&' -> '||'
...
6 planted: 6 caught, 0 missed, 0 hung
```

The project's private version plants more kinds of error and replays full recordings for each one. The idea is the same.

[Back to the workshop](../README.md)
