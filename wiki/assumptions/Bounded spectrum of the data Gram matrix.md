---
type: assumption
summary: The eigenvalues of the data Gram matrix grow at most geometrically along the spectrum and the largest eigenvalue is at least twice the second largest.
axis: data
source: "[[li2022analyzing]]"
locator: "Assumption C.1"
review: draft
---

Let $X \in \mathbb{R}^{n \times d}$ be the matrix whose rows are the training inputs, and let its eigenvalues be ordered $\lambda_1 \ge \dots \ge \lambda_r > 0$ with $r = \operatorname{rank}(X)$. There is a constant $\chi > 1$ such that for every $i \in \{1, \dots, r-1\}$

$$\lambda_i(X^\top X) \le \chi\, \lambda_{i+1}(X^\top X),$$

and the largest eigenvalue satisfies

$$\lambda_1(X^\top X) \ge 2\, \lambda_2(X^\top X).$$

> [!notation]
> - $r$ — the rank of the data Gram matrix $X^\top X$: the number of its nonzero eigenvalues.
> - $\chi$ — the bound on the ratio between adjacent eigenvalues of the data Gram matrix.

```quote
There exists some constant $\chi>1$, s.t. for all $i\in[r-1]$, $\lambda_{i}(\mathbf{X}^{\top}\mathbf{X})\leq\chi\lambda_{i+1}(\mathbf{X}^{\top}\mathbf{X})$. Moreover, $\lambda_{1}(\mathbf{X}^{\top}\mathbf{X})\geq 2\lambda_{2}(\mathbf{X}^{\top}\mathbf{X}).$ [...] The first assumption is about the eigenvalue spectrum of $\mathbf{X}^{\top}\mathbf{X}$. [...] Note the second part of the assumption is a relaxed version of Assumption 3.7. [...] In our CIFAR-10 1k-subset with samples’ mean subtracted, $\lambda_{1}/\lambda_{2}=\chi\approx 3$.
```

## Remarks

- The first part bounds the ratio between adjacent eigenvalues of the data Gram matrix: the spectrum may not have arbitrarily large gaps in its middle. The second part requires the largest eigenvalue to be at least twice the second largest.
- The source notes that the second part is a relaxed version of its Assumption 3.7, which requires that all eigenvalues of the network Gram matrix other than the largest be below $1/\eta$ at all times, a condition on the run rather than on the data. The source reports measuring $\lambda_1 / \lambda_2 = \chi \approx 3$ on a mean-subtracted 1,000-example subset of CIFAR-10.
- This note bounds adjacent ratios of the spectrum of the data Gram matrix; the wiki also records [[Bounded condition number of the tail Gram matrix]], which bounds the condition number of the Gram matrix of the data tail instead. The two notes bound different quantities.
