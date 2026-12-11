---
type: assumption
axis: data
summary: The data distribution has mean zero, a covariance whose average eigenvalue is bounded away from zero, and satisfies a log-Sobolev inequality.
source: "[[latourellevigeant2026generalization]]"
locator: "Assumption 2"
review: draft
---

The inputs are drawn from a distribution $\mathcal{D}$ on $\mathbb{R}^d$ with mean zero and covariance $\Sigma$, whose average eigenvalue $\operatorname{tr}(\Sigma)/d$ is bounded below by a positive constant, and $\mathcal{D}$ satisfies a log-Sobolev inequality with a constant that does not grow with the dimension. The distribution may be multimodal and have arbitrary higher-order dependence; the condition is a concentration requirement, not a restriction to a Gaussian.

```quote
Assumption 2 (Regularity of the data distribution) .
The data distribution $\pi_{0}\in\mathscr{P}(\mathbb{R}^{d})$ satisfies the following conditions:
(a)
Mean and covariance: The first and second moments of $\pi_{0}$ satisfy
$$\mathbb{E}_{{\bm{x}}\sim\pi_{0}}[{\bm{x}}]=0,\qquad\mathbb{E}_{{\bm{x}}\sim\pi_{0}}[{\bm{x}}{\bm{x}}^{\mathsf{T}}]={\bm{\Sigma}},$$
and $\liminf_{d\to\infty}\frac{{\rm Tr}({\bm{\Sigma}})}{d}\geq c>0$
for some constant $c>0$.
(b)
Logarithmic Sobolev inequality: There exists a constant $C_{\mathrm{LSI}}\geq 1$ such that $\pi_{0}$ satisfies the log-Sobolev inequality
$$\mathrm{Ent}_{\pi_{0}}(f^{2})\leq 2C_{\mathrm{LSI}}\mathbb{E}_{\pi_{0}}[\|\nabla f\|_{2}^{2}]$$
```

## Remarks

- The source imposes the log-Sobolev inequality mainly for convenience and says it expects the results to extend to other high-dimensional concentration assumptions, such as inputs obtained by a linear map from a vector with independent sub-Gaussian entries (Section 3, after Assumption 2).
- The condition is on the data alone. It does not fix the dimension, the sample size or any ratio between them; those are the [[proportional growth of the sample and the input dimension]].
