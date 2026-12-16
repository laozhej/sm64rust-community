# Reading the results

## Engineering snapshot · 15 December 2026

The internal report listed **26 modules with matching direct tests**. Its manifest contained **160 recordings spanning 576,463 frames**. Its execution counters covered **152 recordings**. That mismatch prevents a reliable current reach percentage from these figures.

At that snapshot **zero of the 26 listed modules met every proof requirement**. Thirteen mutation reports referred to older source revisions. One previously qualifying module lost its status because its source changed. That tells us to refresh the evidence. It says nothing on its own about whether the new version behaves differently.

These figures describe a private report. The underlying engine results cannot be reproduced from this repository. The [lab](../lab/README.md) is reproducible independently. Neither set of figures measures the percentage of the game completed.

## What can go wrong with a green check?

Suppose a program produces both a position and a color. Plant an error that changes only the color. A position-only trace could match for an hour, even though the defect is visible immediately.

| Observation | Supported claim | Question still open |
|---|---|---|
| An entry counter increments | The function ran | Did the changed branch run? |
| A direct test differs after planting an error | A test notices that change | Can a recording reveal it? |
| A complete replay diverges | At least one recorded field differs | What caused the first difference? |
| A run stops early | The experiment is incomplete | Would a completed trace differ? |

For an update, record the date, scope, exact input set, definitions, changes since the prior report and limitations. If the definition changes, start a new comparison. Keep old reports dated so a reader can follow the decision.

[Back to the workshop](../README.md)
