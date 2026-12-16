---
type: definition
kind: object
summary: "The ripple effect of a factual edit is the set of facts a model must insert, modify or delete to reflect the world state after the edit; its severity is their number."
source: "[[cohen2024evaluating]]"
locator: "Section 3"
review: draft
---

For a model with knowledge graph $\mathcal{K}$ and an edit $\delta$ that changes one triple, the **ripple effect of the factual edit** is the set $\mathcal{R}(\delta)$ of triples that the model implicitly needs to insert, modify or delete from $\mathcal{K}$ to reflect the world state after the edit. The **severity** of the edit is the number of facts affected, $\lvert \mathcal{R}(\delta) \rvert$. The source evaluates facts within two hops of the subject or object of the edit.

```quote
Formally, for a given model, assume a knowledge-graph ${\mathcal{K}:=\{(e_{i},r_{i},o_{i})\}_{i=1}^{N}}$ of $N$ factual triplets, representing the model’s knowledge, and let $\delta:(e,r,o)\rightarrow(e,r,o^{\prime})$ be an edit request for $\mathcal{K}$.
We define the ripple effect of $\delta$ on $\mathcal{K}$, as the set of triplets $\mathcal{R}(\delta)$ that the model implicitly needs to inject, modify, or delete from $\mathcal{K}$ to reflect the world state after the edit. [...] We refer to the number of facts affected by a single edit $\delta$ (i.e. $|\mathcal{R}(\delta)|$) as its severity.
```

> [!notation]
> - $\mathcal{K}$ — the knowledge graph of factual triples that represents what the model knows.
> - $\delta$ — the factual edit request, from one triple to another.
> - $\mathcal{R}(\delta)$ — the ripple effect of the edit: the set of triples the model must insert, modify or delete.

## Remarks

The source writes the knowledge graph as `\mathcal{K}`, the edit as `\delta` and its ripple effect as `\mathcal{R}(\delta)`; these are also the symbols of this note. It reports that different edits have ripple effects of different magnitude, and that editing popular entities tends to have higher severity because more facts are related to them.
