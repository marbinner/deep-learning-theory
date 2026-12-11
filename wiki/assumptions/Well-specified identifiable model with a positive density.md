---
type: assumption
summary: The data density is a member of the model family, every other parameter gives a different density, and every model density is positive everywhere.
axis: architecture
source: "[[song2020sliced]]"
locator: "Appendix B.2, Assumptions 4 and 5"
uses: ["[[Score function]]"]
review: draft
---

The density $\rho$ of the data is the density of the model at some parameter value, $\rho = q_{\theta^\star}$; no other parameter value gives the same density; and every model density is positive, $q_\theta(x) > 0$ for every $\theta$ and every $x$.

```quote
The model family $\{p_{m}(\mathbf{x};{\boldsymbol{\theta}})\mid{\boldsymbol{\theta}}\in\Theta\}$ is well-specified, i.e., $p_{d}(\mathbf{x})=p_{m}(\mathbf{x};{\boldsymbol{\theta}}^{*})$. Furthermore, $p_{m}(\mathbf{x};{\boldsymbol{\theta}})\neq p_{m}(\mathbf{x};{\boldsymbol{\theta}}^{*})$ whenever ${\boldsymbol{\theta}}\neq{\boldsymbol{\theta}}^{*}$.

Assumption 5 (Positiveness) . $p_{m}(\mathbf{x};{\boldsymbol{\theta}})>0,\forall{\boldsymbol{\theta}}\in\Theta$ and $\forall\mathbf{x}$.
```

## Remarks

- The source's parameter is written `θ*`; this note writes $\theta^\star$, following [[Notation]].
- The source splits the condition into an identifiability assumption, which also states that the model contains the data density, and a positiveness assumption. This note states them as one condition because the consistency result uses them together.