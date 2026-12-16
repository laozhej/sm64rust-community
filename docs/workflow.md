# How we use AI to test a translation

AI assistance is most useful when a reviewer can challenge a specific claim. A second model can repeat the first model's assumptions. We separate the work and require an example capable of proving the claim wrong.

## A review you can repeat

1. **Describe the contract.** State the inputs, observable effects, starting state and ambiguous cases. Write down a passing example before seeking errors.
2. **Let an author propose a change.** Ask for one change and the smallest test that motivates it. Keep unrelated cleanup separate.
3. **Give a reviewer the contract first.** Ask for predictions before revealing the patch. Compare the predictions and run the tests.
4. **Break one thing deliberately.** On a disposable copy, remove one check. A useful test should identify the resulting difference. Record a crash separately.
5. **Keep the counterexample.** Write down the false assumption, the input that exposed it, the expected outcome and what would make the lesson obsolete. Link the test in the review.

## Copyable prompts

**Author**

> Read the contract in lab/README.md. State one guarantee that the current interface cannot establish. Give two inputs that look identical to the checker but require different verdicts. Propose the smallest interface change that separates them. Predict each test result before editing.

**Reviewer**

> Start with the written contract. List one valid run and three invalid runs that would expose independent mistakes. Explain which observations are necessary to tell them apart. Then inspect the proposed change. Identify a counterexample or name the exact cases you checked. Do not claim to have run commands you did not run.

**Maintainer**

> Summarize the assumptions, the first differing tick, the commands actually run and any remaining uncertainty. Separate evidence from the public example from claims requiring engine access. Recommend one next check.

## Example review note

**Claim** — Equal lengths establish that both runs finished.  
**Counterexample** — Both runs lost the fourth tick. They match each other and have length three.  
**Correction** — Compare both lengths to the requested duration from outside the trace.  
**Control** — Request three ticks and replay the same pair. They should now pass.  
**Status** — Proposed change to the teaching lab. A separate process check would still be needed to establish successful termination.

Share the final explanation and reproducible inputs. Omit private prompts, raw session histories, access details and internal build artifacts.

[Back to the workshop](../README.md)
