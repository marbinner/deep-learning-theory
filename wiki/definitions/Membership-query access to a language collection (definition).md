---
type: definition
kind: procedure
summary: "An algorithm has membership-query access when at each step it may ask finitely many questions of whether a string belongs to a chosen candidate language, but not to the target."
axis: algorithm
source: "[[charikar2024exploring]]"
locator: "Section 2.1"
review: draft
---

In the [[Language generation in the limit (definition)|language generation in the limit]] task, an algorithm with **membership-query access** to a language collection $\mathcal{C}$ may at each step make finitely many queries of the form "is $x\in C_i$?" for any string $x\in\mathcal{U}$ and any candidate language $C_i\in\mathcal{C}$ of its choice. It cannot ask whether $x$ belongs to the unknown target language $\mathcal{K}$.

```quote
Here, at each step, an algorithm is allowed to make finitely many queries to an oracle of the form “$w\in L_{i}$?”, for any $w\in\Sigma^{*}$ and any $L_{i}\in\mathcal{C}$ of its choice. Notably, the algorithm cannot make the query “$w\in K$?” corresponding to the unknown target language $K$.
```

## Remarks

The source writes the queried string as `w` and the universe as `\Sigma^{*}`; this note writes them $x$ and $\mathcal{U}$, following the wiki's notation. Membership queries to candidate languages differ from asking about the target language, and no membership-query algorithm non-uniformly generates from every countable collection (Theorem 2 of the source).
