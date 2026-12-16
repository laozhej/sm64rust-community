# Wanted: situations our tests do not reach yet

We plant small deliberate errors in translated code and check whether a test notices. The situations below had errors that **no test noticed**, and no recorded run reached them. A [replay challenge](replay-challenge.md) run that exercises one of them closes a real gap.

These come from planted-error reports dated 13 to 15 December 2026, made against older source versions. A fresh run is pending, so some may already be covered. We will date the next update.

| Situation | What to show in a run | Planted errors missed |
|---|---|---|
| A Bob-omb exploding or being defeated | Defeat or detonate Bob-ombs in different ways: thrown, punched, exploding near Mario | 7 of 11 |
| Chain Chomp breaking free | Ground-pound the post until the Chomp is released, and watch it leave | 4 of 12 |
| A Koopa noticing Mario and running away | Approach shelled Koopas from different angles and distances, then follow them | 9 of 22 |
| A Koopa running after losing its shell | Knock a Koopa out of its shell and let it run | 2 of 11 |
| Koopa the Quick near a rolling ball | Race Koopa the Quick when a rolling ball crosses his path | 3 of 12 |
| An object being thrown, placed or dropped | Pick up an object, then throw it, set it down or get hit while holding it | 4 of 19 |
| Copying and erasing a save file | Use the file select screen to copy one file and erase another | 4 of 15 |

"Missed" counts errors that neither the direct function tests nor any recorded run caught. Some may turn out to be harmless changes. Those get a written reason rather than a new run.

Have an idea but no recording? Describe the moment in a [test idea issue](https://github.com/sm64rs/community/issues/new?template=counterexample.md). Say what to do, when and what to watch, and mark it untested.

[Back to the workshop](../README.md)
