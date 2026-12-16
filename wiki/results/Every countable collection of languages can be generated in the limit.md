---
type: result
summary: "For every countable collection of infinite languages over a countable universe, an algorithm generates from any language in the collection in the limit against every adversarial enumeration."
rigor: proved
kind: theorem
provenance: published
source: "[[kleinberg2024language]]"
locator: "Section 2, result (2.1)"
assumes: ["[[Language generation in the limit (definition)]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

For every countable collection $\mathcal{C}$ of infinite languages over a countable universe $\mathcal{U}$, there is an algorithm with the following property: for every target language $\mathcal{K}\in\mathcal{C}$ and every enumeration of $\mathcal{K}$ by an adversary, the algorithm generates from $\mathcal{K}$ in the limit, as defined in [[Language generation in the limit (definition)|language generation in the limit]]. That is, after some finite step $t^\star$ that may depend on $\mathcal{K}$ and the enumeration, every output $a_t$ lies in $\mathcal{K}\setminus\mathcal{S}_t$.

```quote
There is an algorithm with the property that for any countable
collection of languages ${\cal C}=\{L_{1},L_{2},L_{3},\ldots\}$,
and any enumeration of one of these languages ${K}$,
the algorithm generates from ${K}$ in the limit.
```

## Remarks

The source first defines a function $f_{\mathcal{C}}$ on the seen set by taking the consistent critical language $L_n$ with largest index $n\le t$ and outputting the lowest-indexed element of $L_n\setminus\mathcal{S}_t$ (Sections 4 and 5, results (4.5) and (4.6)). It then implements this function using only membership queries to the candidate languages by gradually increasing the prefix length $m$ over time (results (5.1) and (5.7)). The algorithm never has to identify the target language; indeed, the same paper recalls that identification in the limit is impossible for many countable collections (Section 1).

The algorithm receives only positive strings, no negative examples and no feedback on its guesses. It may eventually generate from an increasingly narrow subset of the target language, so this result guarantees validity but not [[Breadth of a generating algorithm (definition)|breadth]].
