---
type: result
summary: "In a faithful acyclic causal model with an exogenous environment not a parent of the response, the invariant causal prediction oracle output is the parents that are the environment's children or parents of the response's affected ancestors."
rigor: proved
kind: proposition
provenance: published
source: "[[mogensen2022ancestry]]"
locator: "Proposition 4.1"
assumes: ["[[Exogenous environments in a faithful acyclic causal model]]"]
uses: ["[[Invariant predictor set under environments]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
independent-of: [target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Under [[Exogenous environments in a faithful acyclic causal model]], if the environment $E$ is not a parent of the response $y$, then the oracle output of invariant causal prediction is

$$S_{\mathrm{ICP}} = \mathrm{PA}_y \cap \bigl(\mathrm{CH}_E \cup \mathrm{PA}(\mathrm{AN}_y \cap \mathrm{CH}_E)\bigr),$$

where $\mathrm{PA}_y$ is the set of causal parents of $y$, $\mathrm{AN}_y$ is the set of causal ancestors of $y$, and $\mathrm{CH}_E$ is the set of causal children of $E$.

```quote
To the best of our knowledge, this characterization is novel.

###### Proposition 4.1.

If $E\not\in\PA_{Y}$, then $S_{\ICP}=\PA_{Y}\cap\left(\CH_{E}\cup\PA(\AN_{Y}\cap\CH_{E})\right)$.

This allows us to efficiently read off $S_{\ICP}$ from the DAG, (e.g., it can naively be done in $\mathcal{O}((d+2)^{2.373}\log(d+2))$ time, where the exponent $2.373$ comes from matrix multiplication).
```

> [!notation]
> - $\mathrm{PA}_y$ — the causal parents of $y$.
> - $\mathrm{AN}_y$ — the causal ancestors of $y$.
> - $\mathrm{CH}_E$ — the causal children of $E$.

## Proof

The source proves the statement in Appendix A.4 by showing that every node in the displayed set lies on a path from $E$ to $y$ that any invariant set must block, and by constructing, for every parent outside the set, an invariant set that does not contain it.

## Remarks

- The formula shows directly that the output is a subset of the causal parents of the response, and that it depends on which parents are children of the environment or parents of such ancestors. The source states in Section 2.2 that the shortcomings of invariant causal prediction relate to settings where the environments act on too few variables or on uninformative ones; in such a setting the displayed set can be small or empty.
- The statement is an oracle result about the population distribution and a known causal graph. It does not say how many environments are needed to estimate the set from data.
- The source notes that this is the only main result that does not extend to the alternative assumption that $E$ is an ancestor of the response but not necessarily exogenous (Section 7.2).
