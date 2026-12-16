---
type: definition
kind: quantity
summary: "The average convergence rate of a kernel matrix: the mean of its eigenvalues, half its trace over its size; the rate at which the training error of the kernel flow decays on average."
source: "[[wang2022when]]"
locator: "Definition 5.1"
review: draft
---

For a positive semi-definite kernel matrix $\mathbf{K} \in \mathbb{R}^{n \times n}$ with eigenvalues $\lambda_1, \ldots, \lambda_n$, the **average convergence rate** of $\mathbf{K}$ is

$$c = \frac{1}{n} \sum_{i=1}^{n} \lambda_i = \frac{\operatorname{tr} \mathbf{K}}{n} .$$

For a kernel flow, the error along the eigenvector of eigenvalue $\lambda_i$ decays at the rate $\mathrm{e}^{-\lambda_i t}$, so $c$ is the mean of the exponential rates of all the directions of the kernel; a larger $c$ means a faster average decay of the training error. The source uses it to compare the two blocks of the [[The neural tangent kernel of a physics-informed neural network|kernel of a physics-informed neural network]]: it says that $\mathbf{K}_1$ **dominates** $\mathbf{K}_2$ when $c_1 \gg c_2$.

```quote
Definition 5.1. For a positive semi-definite kernel matrix $\bm{K}\in\mathbb{R}^{n\times n}$, the average convergence rate $c$ is defined as the mean of all its eigenvalues $\lambda_{i}$'s, i.e. [...] In particular, for any two kernel matrices $\bm{K}_{1},\bm{K}_{2}$ with average convergence rate $c_{1}$ and $c_{2}$ respectively, we say that $\bm{K}_{1}$ dominates $\bm{K}_{2}$ if $c_{1}\gg c_{2}$.
```

## Remarks

- The definition is the source's Definition 5.1; [[liu2024preconditioning]] states the same quantity as its Definition 3.8, as the average of the eigenvalues of its kernel, and proves a lower bound on it from the condition number of the problem.
- The trace form makes it cheap to compute: it needs the diagonal of the kernel matrix alone, which is what the adaptive-weight algorithm of [[wang2022when]] uses.
- The domination relation is the source's own, with no threshold on $\gg$: it compares the mean rates of the residual block and of the data block of the kernel, and the discrepancy between them is what its adaptive weights correct.