---
type: result
summary:
rigor: proved
kind: theorem
provenance: published
source: "[[]]"
locator:
assumes: []
uses: []
models: []
architectures: []
review: draft
---

State the result here, before any heading, in this wiki's notation: the setting, every assumption (as a link to its assumption note), and the conclusion. Link each defined term to its definition.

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
