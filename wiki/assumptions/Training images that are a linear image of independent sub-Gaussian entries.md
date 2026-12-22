---
type: assumption
axis: data
summary: Each clean input is the square root of a covariance matrix times a vector of independent centred sub-Gaussian entries of variance one, with a bounded covariance whose normalized trace converges.
source: "[[urfin2026first]]"
locator: "Section 2 and Appendix D.1"
review: draft
---

The $n$ clean inputs are independent and each is $x_i = \Sigma^{1/2} z_i$, where $z_i \in \mathbb{R}^d$ has independent sub-Gaussian entries of mean zero and variance one. The largest eigenvalue of the covariance $\Sigma$ stays bounded as $d \to \infty$, and $\operatorname{tr}(\Sigma)/d$ converges to a constant.

```quote
We assume that the data are of the form $\bm{\mathrm{x}}=\bm{\Sigma}^{1/2}\bm{\mathrm{z}}$, where $\bm{\mathrm{z}}$ has independent zero-mean, unit-variance, sub-Gaussian entries, with a covariance $\bm{\Sigma}$ such that $\lambda_{\mathrm{max}}(\bm{\Sigma})=O(1)$ and $\Tr(\bm{\Sigma})/d$ converges to a constant denoted by $\sigma^{2}$ as $d\to\infty$.
```

> [!notation]
> - $z_i$ — the vector of independent entries from which the input $x_i$ is made.

## Remarks

- [[Random design with a general covariance]] asks for a finite twelfth moment of the entries in place of sub-Gaussian tails. It asks also that the whole spectrum of the covariance converges, which this condition does not.
- On face images the source counts about $n$ large kernel eigenvalues, not the $d$ that it derives under this condition. It says that this likely reflects the strong anisotropy and the low intrinsic dimension of natural images (Section 3.1).
- The theorem of the source for $n$ proportional to $d$ asks in addition that the distribution of the eigenvalues of $\Sigma$ converges.
