---
type: assumption
summary:
axis:
source:
locator:
review: draft
---

State the assumption here, before any heading, precisely enough that a result can cite it by name and need not repeat it. One note holds one condition on one part of the setup, and `axis` names that part: data, target, architecture, initialization, objective, algorithm, regime or trajectory (`dlt schema` says what each is). A note that only lists the conditions a source treats as one has no `axis` and names them in `assumes`.

<!-- Under the statement of a published assumption (one with a `source`), keep the passage in which the source states it, copied from what `dlt source <key>` prints, with `[...]` for what you leave out. Delete this comment, and the block too if the source states it in no one passage:

```quote
Assumption 1. The inputs are ...
```
-->

<!-- Declare every symbol that the notes in `notation/` do not define, one per line, and delete this comment:

> [!notation]
> - $s$ — what the symbol stands for.
-->

## Remarks

Optional: what the assumption rules out, and which weaker or stronger conditions are related. A weaker condition on the same part of the setup, one that every setup meeting this one meets too, also goes in `implies`.
