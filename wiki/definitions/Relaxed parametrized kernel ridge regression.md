---
type: definition
kind: procedure
summary: Kernel ridge regression in which the kernel matrix itself is optimized over all positive semi-definite entry-wise non-negative matrices with ones on the diagonal, a relaxation of optimizing over Mahalanobis kernels.
axis: [architecture, objective, algorithm]
source: "[[beaglehole2024average]]"
locator: "Problem 7"
uses: ["[[Kernel ridge regression (definition)]]", "[[Mahalanobis kernel]]"]
review: draft
---

Let $Y$ be the matrix of one-hot labels of the training sample, $A$ the matrix of the regression coefficients, and $k$ a candidate kernel matrix on the training samples. The **relaxed parametrized kernel ridge regression** problem is

$$\inf_{A, k}\; \operatorname{tr}\!\left((Y - Ak)(Y - Ak)^\top\right) + \mu \operatorname{tr}(k A^\top A),$$

where the infimum is over all $A$ and over all positive semi-definite, entry-wise non-negative matrices $k$ with ones on the diagonal. It relaxes the parametrized kernel ridge regression of [[beaglehole2024average]], which optimizes the coefficients and the Mahalanobis matrix $M$ of a [[Mahalanobis kernel]] jointly; when the data has full column rank the two problems have the same solution, so the relaxation is without loss of generality there.

```quote
We now relax the optimization over matrices $M$ by optimizing over all p.s.d., entry-wise non-negative kernel matrices $k\in\mathbb{R}^{nK}\times\mathbb{R}^{nK}$ with ones on diagonal and compute the optimal value of the following relaxed parametrized KRR minimization: [...] $\displaystyle\underset{A,k}{\mathrm{inf}}\,\tr\left((Y-Ak)(Y-Ak)^{T}\right)+\mu\tr(kA^{T}A).$ [...] Optimizing over all p.s.d., entry-wise non-negative $k$ with ones on diagonal is not always equivalent to optimizing over all $M$. Thus, in general, this provides only a relaxation. However, if the data $X$ is full column rank (as in our asymptotic analysis), then the optimizations (6) and (7) have the same solution and, thus, the relaxation is without loss of generality.
```

> [!notation]
> - $\mu$ — the ridge parameter of the relaxed parametrized kernel ridge regression of the source; it penalizes the coefficient matrix through the kernel matrix.
> - $A$ — the matrix of the regression coefficients of the relaxed parametrized kernel ridge regression, one column of coefficients per training sample.
> - $Y$ — the matrix of one-hot labels of the training sample, with one column per sample. Here $Y$ stands for the labels, not for an output layer.

## Remarks

- The relaxation is what makes the optimum computable: [[The collapsed Gram matrix is the unique optimum of relaxed parametrized kernel ridge regression]] states the unique optimal kernel matrix of this problem, and the source argues that the kernel learned by the [[Recursive feature machine]] is biased towards it, because the machine sets $M$ to the [[Average gradient outer product (definition)|average gradient outer product]] and then solves the regression optimally for that $M$.
- The ones on the diagonal keep every candidate a correlation-like matrix; entry-wise non-negativity and positive semi-definiteness are the conditions under which a matrix of pairwise similarities can play the role of a kernel on the data.
- The source writes the data and labels with all $Kn$ samples of $K$ classes stacked in columns, writing the sample count with a capital N; this wiki stacks samples in the rows of $X$ and writes $n$ for the sample size.