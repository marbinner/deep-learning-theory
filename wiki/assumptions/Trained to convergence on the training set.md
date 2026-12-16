---
type: assumption
summary: The parameter vector is the one obtained by training on the training set to convergence, so the analysis evaluates the model at a local optimum.
axis: algorithm
source: "[[singh2022phenomenology]]"
locator: "Section 4"
review: draft
---

The estimator is the parameter vector obtained by training on the training sample $S$ to convergence, denoted $\theta^\star$ and understood as a local optimum of the empirical risk.

```quote
The parameter estimator, $\widehat{{\boldsymbol{\theta}}}_{S}$, in this context refers to the parameters obtained by training to convergence using the training set $S$, and which we will henceforth denote by ${{\boldsymbol{\theta}}^{\star}}:=\widehat{{\boldsymbol{\theta}}}_{S}$ (to emphasize the fact that we are at the local optimum).
```

## Remarks

- The source's experiments train by stochastic gradient descent, with an architecture and initialization that the result that cites this condition names separately.
- The condition says nothing about how many epochs training takes or what the training trajectory does before convergence.
