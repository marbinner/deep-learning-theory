---
type: assumption
summary: Near the true parameter, the second parameter derivatives of the model log-density and of the products of its first derivatives are Lipschitz in the parameters, with square-integrable constants.
axis: architecture
source: "[[song2020sliced]]"
locator: "Appendix B.4, Assumption 9"
review: draft
---

Near the true parameter, the second derivatives of the model log-density with respect to the parameters, and the second derivatives of the products of its first parameter derivatives, are Lipschitz continuous in the parameters in the Frobenius norm. The Lipschitz constants are functions of the input whose squares have finite expectation under the data distribution.

```quote
Assumption 9 (Lipschitz smoothness on second derivatives) .

For ${\boldsymbol{\theta}}_{1}$, ${\boldsymbol{\theta}}_{2}$ near ${\boldsymbol{\theta}}^{*}$, and $\forall i,j$,

$\displaystyle\left\lVert\nabla_{\boldsymbol{\theta}}^{2}\partial_{i}\partial_{j}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})-\nabla_{\boldsymbol{\theta}}^{2}\partial_{i}\partial_{j}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\right\rVert_{F}$
$\displaystyle\leq M_{ij}(\mathbf{x})\left\lVert{\boldsymbol{\theta}}_{1}-{\boldsymbol{\theta}}_{2}\right\rVert_{2}$

$\displaystyle\left\lVert\nabla_{\boldsymbol{\theta}}^{2}\partial_{i}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})\partial_{j}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})-\nabla_{\boldsymbol{\theta}}^{2}\partial_{i}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\partial_{j}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\right\rVert_{F}$
$\displaystyle\leq N_{ij}(\mathbf{x})\left\lVert{\boldsymbol{\theta}}_{1}-{\boldsymbol{\theta}}_{2}\right\rVert_{2}$

and

$\displaystyle\mathbb{E}_{p_{d}}[M_{ij}^{2}(\mathbf{x})]<\infty,\quad\mathbb{E}_{p_{d}}[N_{ij}^{2}(\mathbf{x})]<\infty,\quad\forall i,j$.
```

## Remarks

- The source states this condition in the appendix that proves asymptotic normality, as Assumption 9; it is what Theorem 3 and Corollary 1 add to the consistency conditions.
- The source writes the model log-density as `l_m` and the coordinates as `i`, `j`; this note says in words what the two Lipschitz conditions bound.