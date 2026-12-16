# SM64Rust

**How do you move a game to Rust without changing how it feels?**

[Try the five-minute Rust lab](lab/README.md) · [Pick a first task](CONTRIBUTING.md) · [Read the AI workflow](docs/workflow.md) · [See the evidence](docs/evidence.md)

SM64Rust is an independent project translating Super Mario 64 gameplay into Rust, one small piece at a time. We want to preserve the details a player can feel, including the strange ones. If a collision happens one frame late, a route that worked yesterday can stop working today.

This is the public workshop for the project's testing methods, research and contributor guides. The engine and its development history stay private. Everything in the workshop can be explored without a ROM or game assets.

## Can you spot the false pass?

Two runs produce these made-up observations. Each letter represents a state measured at the end of a tick.

| Tick | 0 | 1 | 2 | 3 |
|---|:---:|:---:|:---:|:---:|
| Reference | A | A | B | C |
| Candidate | A | A | B | — |

A checker that compares pairs until either run ends reports a perfect match. The candidate quietly lost the last tick.

**Your first contribution could be a test that catches a mistake like this.** The [Rust lab](lab/README.md) includes a broken checker, a stricter checker and small synthetic cases. Try to find a pair of runs they both accept incorrectly. Explain the missing rule and show the smallest example.

## What we're testing

| Question | How we investigate it |
|---|---|
| Did a translated function make the same decision? | Give both implementations the same carefully chosen inputs. |
| Would the test catch a mistake? | Plant one deliberate error and look for the first changed observation. |
| Does the difference survive a full update? | Replay the same inputs and compare the recorded state frame by frame. |
| Can someone else verify the claim? | Identify the build, inputs, checks, exclusions and first difference. |

Our translation reference is a PC build of the C code. Cartridge behavior is a separate research question. A [worked example and dated status report](docs/evidence.md) explain how much a passing test tells us.

## Where you can help

- **New to Rust?** Add a two-line test for a missing tick or explain why a comparison stops early.
- **Know the game?** Describe a precise edge case. Tell us which input changes, when it matters and what to measure.
- **Build testing tools?** Challenge a checker with synthetic data. Include a case that should still pass.
- **Work with AI?** Try the [separate author and reviewer prompts](docs/workflow.md). Document a wrong assumption that survived the first review.

Start with [one small task](CONTRIBUTING.md). A reproducible counterexample is useful even if you have no fix. Public contributions can be reviewed and merged here. If a finding informs a private test, the maintainer can report the outcome here without sharing private artifacts.

## Project boundaries

This repository contains original educational examples and documentation. It does not distribute the game, engine, decompilation, ROMs, extracted data, save states or screenshots. Please keep those materials out of issues, commits and attachments. This independent project is unaffiliated with Nintendo.

## Licence

Code in this repository (the `lab` folder and any other source files) is under the [MIT licence](LICENSE). Documentation and other text are under [Creative Commons Attribution 4.0](LICENSE-docs). Copyright belongs to the SM64Rust contributors.
