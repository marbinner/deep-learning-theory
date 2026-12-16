---
type: definition
kind: property
summary: "A predictor subset is minimally invariant when it is invariant and no proper subset is invariant; the union of all such sets is the invariant ancestry search output."
source: "[[mogensen2022ancestry]]"
locator: "Definition 3.1 and Equation (2)"
review: draft
---

A predictor subset $A \subseteq \{1, \dots, d\}$ is **minimally invariant** when $A$ is invariant and no proper subset of $A$ is invariant, in the sense of [[Invariant predictor set under environments]]. The collection of all minimally invariant subsets is written $\mathcal{MI}$. The oracle output of invariant ancestry search is

$$S_{\mathrm{AS}} = \bigcup_{A \in \mathcal{MI}} A,$$

with the union over an empty collection equal to the empty set.

```quote
Let $S\subseteq[d]$. We say that $S$ is minimally invariant if and only if

$$S\in\mathcal{I}\,\,\text{and}\,\,\forall S^{\prime}\subsetneq S:\,\,S^{\prime}\not\in\mathcal{I};$$

that is,
$S$ is invariant and no subset of $S$ is invariant.
We define $\mathcal{MI}\coloneqq\{S\mid S\text{ minimally invariant}\}$.
[...]
we denote the hypothesis that a set $S$ is minimally invariant by

$$H_{0,S}^{\mathcal{MI}}:\quad S\in\mathcal{MI}$$

(and the alternative hypothesis, $S\notin\mathcal{MI}$, by $H_{A,S}^{\mathcal{MI}}$)
and define the quantity of interest

$$S_{\AS}\coloneqq\bigcup_{S:H_{0,S}^{\mathcal{MI}}\,\text{true}}S$$

(2)

with the convention that a union over the empty set is the empty set.
```

> [!notation]
> - $A$ — a subset of predictor indices.
> - $\mathcal{I}$ — the set of all invariant predictor subsets.
> - $\mathcal{MI}$ — the set of all minimally invariant predictor subsets.
> - $S_{\mathrm{AS}}$ — the oracle output of invariant ancestry search.

## Remarks

- The source writes a subset as $S$; this note writes $A$ because the wiki reserves $S$ for the training sample.
- The source proves that minimal invariance can be checked by removing one element at a time (Proposition 3.2), and that $S_{\mathrm{AS}}$ is an invariant subset of the ancestors of the label containing $S_{\mathrm{ICP}}$ (Propositions 3.3 and 3.4).
