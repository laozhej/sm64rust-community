# Wanted: situations where our tests miss mistakes

We plant small deliberate errors in translated code and check whether a test notices. In the situations below, some planted errors went **undetected**: neither the direct function tests nor any replay of our recordings showed a difference. A [replay challenge](replay-challenge.md) run that shows the behaviour clearly can close the gap.

Undetected is not the same as unreached. A recording can run through a situation and still not measure the thing that changed. We do not yet have per-function reach figures for these, so each entry is marked "reach unknown".

| Status | Meaning |
|---|---|
| Unreached | No recording runs the code |
| Reached | A recording runs the code |
| Undetected | A planted change makes no visible difference in any test |
| Verified | Every requirement of our evidence standard is met |
| Awaiting refresh | The evidence belongs to an older version of the code |

These come from planted-error reports dated 13 to 15 December 2026, made against older source versions. A fresh run is pending, so some may already be covered. We will date the next update.

| Situation | What to show in a run | Planted errors missed | Status |
|---|---|---|---|
| A Bob-omb exploding or being defeated | Defeat or detonate Bob-ombs in different ways: thrown, punched, exploding near Mario | 7 of 11 | Undetected, reach unknown, awaiting refresh |
| Chain Chomp breaking free | Ground-pound the post until the Chomp is released, and watch it leave | 4 of 12 | Undetected, reach unknown, awaiting refresh |
| A Koopa noticing Mario and running away | Approach shelled Koopas from different angles and distances, then follow them | 9 of 22 | Undetected, reach unknown, awaiting refresh |
| A Koopa running after losing its shell | Knock a Koopa out of its shell and let it run | 2 of 11 | Undetected, reach unknown, awaiting refresh |
| Koopa the Quick near a rolling ball | Race Koopa the Quick when a rolling ball crosses his path | 3 of 12 | Undetected, reach unknown, awaiting refresh |
| An object being thrown, placed or dropped | Pick up an object, then throw it, set it down or get hit while holding it | 4 of 19 | Undetected, reach unknown, awaiting refresh |
| Copying and erasing a save file | Use the file select screen to copy one file and erase another | 4 of 15 | Undetected, reach unknown, awaiting refresh |

"Missed" counts errors that neither the direct function tests nor any recorded run caught. Some may turn out to be harmless changes. Those get a written reason rather than a new run.

Have an idea but no recording? Describe the moment in a [test idea issue](https://github.com/sm64rs/sm64rust-community/issues/new?template=counterexample.md). Say what to do, when and what to watch, and mark it untested.

[Back to the workshop](../README.md)
