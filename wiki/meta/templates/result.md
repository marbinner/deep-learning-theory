---
type: result
summary:
rigor: proved
kind: theorem
provenance: published
source: "[[]]"
locator:
assumes: []
independent-of: []
shows: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

State the result here, before any heading, in this wiki's notation: the setting, every condition it holds under (as a link to the note of the condition), and the conclusion. Link each defined term to its definition. A condition restricts one part of the setup: the data, the target, the architecture, the initialization, the objective, the algorithm or the regime. Name the conditions in the text or in `assumes`, and list under `independent-of` the parts on which the result does not depend. An empirical result lists under `unreported` the parts that its source does not report. `shows` names the phenomenon or the property that the result says occurs in its setting (`excludes` the one that it says does not), and `quantity` the quantity that it determines, bounds or measures.

<!-- Under the statement of a published result, keep the passage in which the source states it, copied from what `dlt source <key>` prints, with `[...]` for what you leave out. Delete this comment, and the block too if the source states it in no one passage:

```quote
Theorem 1. Suppose that ... Then ...
```
-->

<!-- Declare every symbol that the notes in `notation/` do not define, one per line, and delete this comment:

> [!notation]
> - $s$ — what the symbol stands for.
-->

## Proof

For a published result: one line saying where the source proves it and by what method, or a sketch. For an original result with `rigor: proved`: the complete proof. With `rigor: heuristic` name this section `Derivation`, and with `rigor: empirical` name it `Method`. An original empirical result also needs `experiment: <name>` in the front matter: code in `crates/dlt-experiments` that measures what the result says.

## Remarks

Optional: what the result does not say, and how it relates to others.
