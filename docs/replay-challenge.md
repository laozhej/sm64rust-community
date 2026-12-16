# Replay challenge

**Status: pilot.** Submissions are open. Verdicts are run privately and posted by hand at first, so expect a few days, and longer while a full test run is in progress.

Send us a controller recording. We play it on the C build and on the build with Rust in it, compare every frame, and post the verdict in your issue. You never need the engine, and we never need your game files.

## What to send

- A Mupen64 movie (`.m64`, version 3) of Super Mario 64, US version, recorded from **power-on**, controller 1. Savestate starts cannot be replayed.
- Up to 9,000 frames (five minutes) for now.
- One sentence on what the run does and why it might be hard: a wall kick at a ledge edge, a Koopa fleeing at an angle, a Bob-omb thrown into another.
- Your own recording, or one whose licence allows reuse. Say which. A TASVideos publication is fine with its number.

Zip the `.m64` and attach it to a [replay challenge issue](https://github.com/sm64rs/sm64rust-community/issues/new?template=replay-challenge.md). Do not attach ROMs, save files, savestates or screenshots.

## What you get back

One of these, posted in your issue:

| Verdict | What it tells you |
|---|---|
| **Same on all N frames** | Every compared field matched on every frame. We also say how much of the game was in Rust at the time. |
| **First difference at frame F** | The first frame and fields that differ, with both values for numbers such as position, velocity and speed. Hashed fields such as objects, camera and sound show only that they differ. |
| **Stopped early** | One build stopped before the end. That is incomplete, not a match. |
| **Refused** | The file breaks a rule above. We say which one. |

Once per-function reach figures are published (after the next full test run), each verdict will also say:

- which translated functions your run executed that no recording had executed before;
- whether it ran the code behind a situation on the [wanted list](wanted.md). This means the code ran, which is not proof the situation happened in a way a test can see.

Whether your run catches a previously missed planted error is known only after a later full test run, and only for runs that are added to the test set.

The compared fields are level, timer, Mario's action, position, velocity and speed, and hashes of every object, the camera, the collision triangles and sound.

## What we keep

We keep the input sequence and nothing else. A run may later be added to the private test set; that is decided case by case and is not promised. If it is added, you are credited in its header. By submitting you license the recording under [CC BY 4.0](../LICENSE-docs), so we can keep and credit it.

## What a pass means

The engine is still mostly C. A pass means the parts already in Rust agreed with C on your run. A difference does not always mean a Rust bug. It may come from the tool, the build or the run, and we will say which once we know.

## Why we ask for runs

Some deliberately planted errors still go unnoticed by every test. The [wanted list](wanted.md) names the situations they sit in. A run that shows one of those situations clearly is the most useful thing you can send.

[Back to the workshop](../README.md)
