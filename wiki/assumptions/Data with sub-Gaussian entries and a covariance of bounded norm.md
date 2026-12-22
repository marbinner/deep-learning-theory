---
type: assumption
summary: Each coordinate of the input has a sub-Gaussian tail with one constant for all coordinates, and the largest eigenvalue of the covariance stays bounded as the dimension grows.
axis: data
source: "[[bonnaire2025why]]"
locator: "Section 3, paragraph on the assumptions; Appendix C.3"
review: draft
---

The inputs $x \in \mathbb{R}^d$ are independent draws from a distribution with covariance matrix $\Sigma = \mathbb{E}[x x^\top]$.

- Each coordinate of $x$ has a sub-Gaussian tail: it exceeds $r$ in absolute value with probability at most $2\, \mathrm{e}^{-r^2 / C}$, with one constant $C$ for all coordinates.
- The largest eigenvalue of $\Sigma$ is bounded by a constant that does not depend on $d$, and $\operatorname{tr}(\Sigma)/d$ converges as $d \to \infty$.

> [!notation]
> - $r$ — a threshold for the absolute value of a coordinate.
> - $C$ — the constant of the sub-Gaussian tail, the same for all coordinates.

```quote
$P_{\bm{\mathrm{x}}}(\bm{\mathrm{x}})$ has sub-Gaussian tails: there exists a constant $C>0$ such that for all $A\geq 0$ and each entry $\bm{\mathrm{x}}_{i}$,
[...]
The data covariance matrix $\bm{\Sigma}=\mathbb{E}_{\bm{\mathrm{x}}\sim P_{\bm{\mathrm{x}}}}[\bm{\mathrm{x}}\bm{\mathrm{x}}^{T}]$ is bounded: there exists a constant $K>0$ independent of $d$ such that $\lambda_{\textrm{max}}(\bm{\Sigma})<K$
```

## Remarks

- [[Training images that are a linear image of independent sub-Gaussian entries]] is a stronger condition. There the whole vector is made from independent entries, while here only the tail of each coordinate is restricted.
- The source uses the condition to replace the projections of an input on random weights by Gaussian variables. It outlines this step and leaves a rigorous version to later work (Appendix C.3).
- The source assumes in addition that the distribution of the eigenvalues of $\Sigma$ converges, and for the size of the large eigenvalues that $\Sigma$ is positive definite (Lemma C.3).
- The source writes $\mathbb{E}[x x^\top]$ for the covariance, which it is for data with mean zero.
