---
type: assumption
summary: Every factoid the training documents carry is a fact, so the observed factoids are a subset of the facts.
axis: data
source: "[[kalai2024calibrated]]"
locator: "Table 1 and Theorem 1"
review: draft
---

The set $V$ of factoids that the training documents carry, with the empty factoid, is a subset of the set $F$ of [[Hallucination|facts]]: every factoid the training data contain is a fact, and the training data contain no hallucination.

```quote
For any $\nu\in\Delta(\Delta(Y))$, any $O\subseteq F\subseteq Y$, any $g\in\Delta(Y)$, and any partition $\Pi\in{\mathcal{P}}(Y)$, [...] Set of observed factoids $O:=\bigl\{f\bigl(x_{\mathrm{train}}^{(i)}\bigr)\mid i=1,2,\ldots,n\bigr\}\cup\{\bot\}\subseteq F$.
```

> [!notation]
> - $V$ — the observed factoids: the factoids that the training data contain, with the empty factoid.

## Remarks

- The condition is weaker than [[Training data contains only facts]]: it says that nothing in the training data is false, and leaves out the further requirement that the facts are exactly the support of the fact distribution and that every fact is described.
- The source states it in the theorem itself, as `O ⊆ F ⊆ Y`, and its proof uses it through `H ⊆ U`.
