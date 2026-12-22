---
type: assumption
summary: A two-layer network gets its first-layer weights from random combinations of the directions found by a spectral estimator on half of the sample, and its readout from ridge regression on the other half.
axis: [architecture, algorithm]
source: "[[defilippis2026optimal]]"
locator: "Algorithm 1 and Eq. (9)"
uses: ["[[Spectral estimator of target directions with a gap rule]]"]
models: ["[[Two-layer network]]"]
review: draft
---

The model is a two-layer network of width $m$,

$$f(x) = \frac{1}{\sqrt{m}} \sum_{j=1}^m a_j\, \varphi(w_j^\top x + b_j),$$

with a bounded, continuous activation that is not constant. The sample is split into two halves.

1. On the first half, compute the [[Spectral estimator of target directions with a gap rule]], which gives $r$ directions. Set each $w_j$ to a random combination of them, with independent normal coefficients of variance $1/r$. Draw the biases $b_j$ from the standard normal distribution.
2. On the second half, fit the readout $a$ by ridge regression with penalty $\lambda$ on the features $\varphi(w_j^\top x + b_j)/\sqrt{m}$.

```quote
Partition the dataset ${\mathcal{D}}$ into two disjoint sets ${\mathcal{D}}_{1}$ and ${\mathcal{D}}_{2}$ [...] Compute the spectral estimator $\hat{{\boldsymbol{W}}}^{\rm sp}\in\mathbb{R}^{r\times d}$ of Def. 3.3 using ${\mathcal{D}}_{1}$. [...] Compute the feature matrix $\Psi\in\mathbb{R}^{n/2\times p}$ on ${\mathcal{D}}_{2}$
```

> [!notation]
> - $a_j$ — the readout weight of unit $j$.
> - $r$ — the number of directions that the spectral estimator keeps.

## Remarks

- The procedure fixes the parameters by an eigenvector computation and a linear solve. It has no initialization and no trajectory in the sense of gradient training.
