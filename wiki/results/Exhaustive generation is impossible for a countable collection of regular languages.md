---
type: result
summary: "There exists a countable collection of regular languages from which no algorithm can exhaustively generate in the limit, so validity and eventual coverage cannot both be guaranteed."
rigor: proved
kind: theorem
provenance: published
source: "[[charikar2024exploring]]"
locator: "Theorem 3"
assumes: ["[[Language generation in the limit (definition)]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

There exists a countable collection $\mathcal{C}$ of regular languages over a countable universe that cannot be exhaustively generated in the limit in the sense of [[Exhaustive language generation (definition)|exhaustive language generation]]: no algorithm can produce outputs that are eventually in the target language and, after some finite time, have a generate-only mode whose outputs with earlier strings cover the whole target language.

```quote
There exists a countable collection $\mathcal{C}$ (of regular languages) that cannot be exhaustively generated in the limit.
```

## Remarks

The proof uses the collection consisting of the integers together with the arithmetic progressions $\{-i,-i+1,\dots\}$ for all integers $i$ (Section 5.1). It gives an adversary enumeration that defeats any exhaustive generator and answers the open question of [[kalavasis2024limits]] on achieving consistency and breadth for all countable collections. The source later shows that the impossibility also holds for randomized algorithms that satisfy the exhaustive generation guarantee with probability greater than one half (Corollary 5.1).

The property is weaker than [[Breadth of a generating algorithm (definition)|generation with breadth]], because exhaustive generation allows earlier outputs to count toward covering the target language; [[A collection is exhaustively generatable exactly when it satisfies Weak Angluin's condition with existence|the characterization]] shows which collections avoid this obstruction.
