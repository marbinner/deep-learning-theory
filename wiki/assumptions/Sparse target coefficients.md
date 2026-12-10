---
type: assumption
summary: The target coefficients of the linear model are sparse, with a fixed number of nonzero entries of equal size.
axis: target
source: "[[woodworth2020kernel]]"
locator: "Section 4"
models: ["[[Linear regression]]"]
review: draft
---

The labels follow a [[linear model with additive noise]] with coefficient vector $\beta^\star$ that has $r^\star$ nonzero entries, each equal to $1/\sqrt{r^\star}$, so that $\lVert \beta^\star \rVert = 1$ whatever $r^\star$ is. The number of nonzero entries $r^\star$ does not grow with the input dimension $d$.

```quote
In order to understand the effect of the initialization on generalization,
consider a simple sparse regression problem, where $\mathbf{x}_{1},\dots,\mathbf{x}_{N}\sim\mathcal{N}(0,I)$ and $y_{n}\sim\mathcal{N}(\left\langle\bm{\beta}^{*},\,\mathbf{x}_{n}\right\rangle,0.01)$ where $\bm{\beta}^{*}$ is $r^{*}$-sparse with non-zero entries equal to $1/\sqrt{r^{*}}$.
```

> [!notation]
> - $r^\star$ — the number of nonzero entries of the target coefficient vector.

## Remarks

- The condition says that the signal is carried by few coordinates, which is what makes the $\ell_1$ norm of the target small: $\lVert \beta^\star \rVert_1 = \sqrt{r^\star}$ against $\lVert \beta^\star \rVert = 1$. A method that selects the smallest Euclidean norm solution cannot exploit that sparsity, and one that selects the smallest $\ell_1$ norm solution can.
- The source writes the sample size `N`; this wiki writes $n$ ([[Notation for data and models]]).
