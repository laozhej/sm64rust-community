# Make one observation someone else can reproduce

Never programmed? [Tell us a weird trick](https://github.com/sm64rs/sm64rust-community/issues/new?template=weird-trick.md) in plain words. That counts as a contribution, and good ones become tests.

Otherwise, choose one task below. Never made a pull request? Follow the [first pull request guide](docs/first-pull-request.md). You can propose a case in an issue or submit a focused pull request against this workshop. No engine access is required. Check existing issues and pull requests for overlap first.

| Task | What to submit | How to tell it is done |
|---|---|---|
| 01 · A repeated tick | A test in [the lab](lab/check.rs) | Two identical runs with tick IDs 0, 1, 1 fail. Repeated letters on distinct ticks still pass. |
| 02 · A shared missing tail | A change to [tracediff](tools/tracediff/src/main.rs) and its tests, or a proposed signature in an issue | The same three ticks pass when three are requested and fail when four are requested. Include a zero-duration case. Replace the `known_gap_` test. |
| 03 · Find the first difference | A change to [tracediff](tools/tracediff/src/main.rs) | When lengths differ, say which ticks are missing or extra instead of only refusing. Keep changed values reported as they are now. |
| 04 · Describe a gameplay boundary | An issue using the example below | A reviewer can identify one variable, two nearby inputs and an observable outcome. Mark predictions as untested. |
| 05 · Review the workflow | A documentation change | Show an instruction two reviewers interpreted differently, then supply clearer wording and an example. |
| 06 · Send a replay | A [replay challenge](docs/replay-challenge.md) issue with an `.m64` | The run follows the rules on that page and says what it exercises. Runs reaching a [wanted situation](docs/wanted.md) come first. |
| 07 · Plant errors in your own code | An issue or pull request using [plant](tools/README.md) | Report one missed plant and either the test that catches it or the reason it cannot change behaviour. |

## Example research note

**Question** — Does a boundary comparison include equality?  
**Setup** — Two synthetic intervals share a single endpoint.  
**Change** — Move the second interval one representable step toward the first, then one step away.  
**Measure** — Record whether contact occurs in each case.  
**Status** — Proposed. An inclusive comparison predicts contact at equality. A strict comparison predicts none. No engine result is claimed.

## Before sending

- Explain what you expect and what would change your mind. Include your command and observed output or mark the idea untested.
- Keep examples original and self-contained. Describe game observations in your own words. Leave out game code, copyrighted assets, binaries, personal details and private logs.
- If AI helped, describe its role and what you verified yourself. Do not paste private conversations.
- Keep the task small enough for someone else to reproduce. Contributions to the lab should keep the existing Rust tests passing. A failing counterexample can be filed as an issue first.

## Claims, by task size

| Task size | How it works |
|---|---|
| Small (under about two hours, the starter tasks here) | Open to everyone, no claim needed. The first pull request that meets the done check is merged; others who solve it are credited in the issue. |
| Tricks, replays and research notes | Send as many as you like. Several people covering the same situation is useful, not wasted. |
| Substantial (labelled `large`) | You may ask in the issue to reserve it for 7 days, once you have had one pull request merged here. A maintainer marks it reserved with the end date. Post progress to extend; an expired reservation reopens the task. |

A comment saying you will work on a small task is welcome but reserves nothing.

## Who answers

SM64Rust is maintained with AI help. Replies from the `sm64rust` account are written by the project's automation, say so, and are approved by a maintainer before they are posted. A maintainer decides what is merged.

## What happens next

A reviewer can reproduce the public case, ask for a smaller example, or explain why the proposed rule needs work. If a maintainer tests the idea privately, the public follow-up can state the scope and outcome. Public acceptance, private reproduction and verified engine changes are three separate decisions. A contribution earns credit through its issue or commit and can stand on its own here.

## Licence of contributions

By submitting a contribution you confirm that you wrote it, or have the right to submit it, and you agree to license it under this repository's terms: [MIT](LICENSE) for code and [CC BY 4.0](LICENSE-docs) for documentation.
