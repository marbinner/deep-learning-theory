---
type: result
summary: "Every countable collection of infinite languages admits an algorithm that non-uniformly generates in the limit, with a sample bound depending only on the target language and the collection."
rigor: proved
kind: theorem
provenance: published
source: "[[charikar2024exploring]]"
locator: "Theorem 1"
assumes: ["[[Language generation in the limit (definition)]]"]
shows: ["[[Non-uniform generation in the limit (definition)]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

There exists an algorithm that non-uniformly generates in the limit from every countable collection of languages: for every such collection $\mathcal{C}$ and every target language $\mathcal{K}\in\mathcal{C}$, there is a bound $t^\star(\mathcal{C},\mathcal{K})$ such that for every enumeration of $\mathcal{K}$ and every step $t$ with $\lvert\mathcal{S}_t\rvert\ge t^\star(\mathcal{C},\mathcal{K})$, the output $a_t$ lies in $\mathcal{K}\setminus\mathcal{S}_t$. This is [[Non-uniform generation in the limit (definition)|non-uniform generation in the limit]], stronger than generation in the limit because the bound does not depend on the enumeration order.

```quote
There exists an algorithm that non-uniformly generates in the limit from every countable collection of languages.
```

## Remarks

The algorithm keeps an intersection $I_t$ of candidate languages consistent with the seen set: starting from the whole universe, it iterates through $L_1,\dots,L_t$ and intersects with each consistent language whose intersection with the current $I_t$ remains infinite (Section 3). It generates any unseen string from the resulting infinite set $I_t$.

The source proves a bound in terms of its non-uniform complexity measure $m_{\mathcal{C}}(L_{i^\star})$: generation succeeds whenever $\lvert\mathcal{S}_t\rvert\ge\max(i^\star,m_{\mathcal{C}}(L_{i^\star})+1)$ (Definition 6 and Theorem 6). To implement the algorithm, the source uses a membership oracle together with an oracle that decides whether the intersection of a finite set of languages is finite (Section 3). The next result, [[No membership-query algorithm non-uniformly generates every countable collection]], shows that membership queries alone do not suffice.
