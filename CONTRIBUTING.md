# Make one observation someone else can reproduce

Choose one task below. You can propose a case in an issue or submit a focused pull request against this workshop. No engine access is required. Check existing issues and pull requests for overlap first.

| Task | What to submit | How to tell it is done |
|---|---|---|
| 01 · A repeated tick | A test in [the lab](lab/check.rs) | Two identical runs with tick IDs 0, 1, 1 fail. Repeated letters on distinct ticks still pass. |
| 02 · A shared missing tail | A proposed checker signature and tests | The same three observations pass when three ticks are requested and fail when four are requested. Include a zero-duration case. |
| 03 · Find the first difference | A small diagnostic for synthetic traces | Distinguish a changed letter from a missing observation. Show expected and actual values and the first affected tick. |
| 04 · Describe a gameplay boundary | An issue using the example below | A reviewer can identify one variable, two nearby inputs and an observable outcome. Mark predictions as untested. |
| 05 · Review the workflow | A documentation change | Show an instruction two reviewers interpreted differently, then supply clearer wording and an example. |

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

## What happens next

A reviewer can reproduce the public case, ask for a smaller example, or explain why the proposed rule needs work. If a maintainer tests the idea privately, the public follow-up can state the scope and outcome. Public acceptance, private reproduction and verified engine changes are three separate decisions. A contribution earns credit through its issue or commit and can stand on its own here.

## Licence of contributions

By submitting a contribution you confirm that you wrote it, or have the right to submit it, and you agree to license it under this repository's terms: [MIT](LICENSE) for code and [CC BY 4.0](LICENSE-docs) for documentation.
