---
type: result
summary: "For every finite collection of infinite languages there is a sample bound depending only on the collection after which the algorithm can enumerate an infinite sequence of new strings from the target language."
rigor: proved
kind: theorem
provenance: published
source: "[[kleinberg2024language]]"
locator: "Section 2, result (2.2)"
assumes: ["[[Language generation in the limit (definition)]]", "[[Finite collection of infinite languages]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

For every finite collection $\mathcal{C}$ of infinite languages over a countable universe, there is a number $q(\mathcal{C})$ depending only on $\mathcal{C}$ such that for every target language $\mathcal{K}\in\mathcal{C}$ and every enumeration of $\mathcal{K}$, once the seen set $\mathcal{S}_t$ contains at least $q(\mathcal{C})$ distinct strings, an algorithm given $\mathcal{S}_t$ can produce an infinite sequence of distinct strings from $\mathcal{K}\setminus\mathcal{S}_t$. The bound does not depend on the target language or on the enumeration order, so this is [[Uniform generation in the limit (definition)|uniform generation in the limit]].

```quote
There is an algorithm with the property that for any finite
collection of languages ${\cal C}$, there is a number $t({\cal C})$,
such that for any language ${K}$ in ${\cal C}$,
and any sequence $S$ of at least $t({\cal C})$ distinct elements from ${K}$,
the algorithm given $S$ can produce an infinite sequence of distinct strings
from ${K}-S$.
```

> [!notation]
> - $q(\mathcal{C})$ — the sample bound that depends only on the finite collection $\mathcal{C}$; the source writes it `t(\mathcal{C})`.

## Remarks

The proof uses the closure $\langle\mathcal{S}_t\rangle$ of the seen set: the intersection of all languages in $\mathcal{C}$ that contain $\mathcal{S}_t$. For a finite collection, one more than the largest size of a finite intersection of a subcollection fixes $q(\mathcal{C})$; after that many distinct strings, $\langle\mathcal{S}_t\rangle$ must be infinite (Section 6). An algorithm with membership queries enumerates $\langle\mathcal{S}_t\rangle\setminus\mathcal{S}_t$ string by string.

The bound and the algorithm are not needed for the general generation-in-the-limit result: there the waiting time depends on the target language and the enumeration order.
