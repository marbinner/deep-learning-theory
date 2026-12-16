---
type: assumption
summary: "Inputs are independent uniform draws from a smooth compact boundaryless Riemannian manifold."
axis: data
source: "[[soleymani2026efficient]]"
locator: "Section 3"
review: draft
---

Let $\mathcal{M}$ be a smooth compact boundaryless Riemannian manifold of dimension $d$. The learners receive $n$ independent labelled samples $(x_i,y_i)$ whose inputs $x_i\in\mathcal{M}$ are drawn uniformly with respect to the canonical Riemannian volume measure. The labels have mean $f^\star(x_i)$ for an unknown continuous regression function $f^\star\in L^2(\mathcal{M})$, and the noise variables are independent, have mean zero, and have variance at most $\sigma^2$.

```quote
We consider a well-specified supervised learning problem on a smooth, compact,
boundaryless Riemannian manifold $\mathcal{M}$ of dimension $d$. Given $n$
independent samples $\mathcal{S}=\{(x_{i},y_{i})\}_{i=1}^{n}$, the inputs
$x_{i}\in\mathcal{M}$ are drawn uniformly (i.e., with respect to the canonical Riemannian
volume measure), and the labels are generated as

$\displaystyle y_{i}=f^{\star}(x_{i})+\epsilon_{i},$

where $f^{\star}\in L^{2}(\mathcal{M})$ is an unknown continuous regression function
and the noise variables $\epsilon_{i}$ are independent, zero mean, and have
variance at most $\sigma^{2}$. The uniformity assumption is made for simplicity; our
results extend to distributions with bounded densities.
```

> [!notation]
> - $\mathcal{M}$ — the smooth compact boundaryless Riemannian manifold of inputs.

## Remarks

- The source states that the uniformity assumption is made for simplicity and that the results extend to distributions with bounded densities (Section 3).
- The source's noise condition is that the noise variables are independent, have mean zero and have variance at most $\sigma^2$; it is a different condition from the bounded conditional variance of [[Conditional noise bound on the label]], which is not the source of this assumption.
