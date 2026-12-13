---
type: result
summary: For a non-polynomial Lipschitz activation and depth at least two, the limiting neural tangent kernel restricted to the unit sphere is positive definite.
rigor: proved
kind: proposition
provenance: published
source: "[[jacot2018neural]]"
locator: "Proposition 2"
assumes: ["[[NTK parameterization]]", "[[Wide hidden layers]]"]
uses: ["[[The tangent kernel of a wide network converges to a deterministic limit at initialization]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

For a non-polynomial Lipschitz activation $\varphi$ and any input dimension $d$, the restriction of the limiting neural tangent kernel $\Theta^{(L)}$ of [[The tangent kernel of a wide network converges to a deterministic limit at initialization]] to the unit sphere $\mathbb{S}^{d-1} = \{x \in \mathbb{R}^d : x^\top x = 1\}$ is positive definite if $L \ge 2$.

```quote
For a non-polynomial Lipschitz nonlinearity $\sigma$, for any input dimension $n_{0}$, the restriction of the limiting NTK $\Theta_{\infty}^{(L)}$ to the unit sphere $\mathbb{S}^{n_{0}-1}=\{x\in\mathbb{R}^{n_{0}}:x^{T}x=1\}$ is positive-definite if $L\geq 2$.
```

## Proof

In the source, Appendix A.4. Write the recursion as $\Theta^{(l+1)} = \Theta^{(l)}D^{(l+1)} + C^{(l+1)}$. The product is positive semi-definite because both factors are, and the pointwise product of positive semi-definite kernels is positive semi-definite. The covariance $C^{(l+1)}$ is positive definite as soon as $C^{(l)}$ is, since a non-constant activation of a non-degenerate Gaussian has a non-degenerate covariance. The base case $C^{(2)}$ is positive definite by expanding the activation in Hermite polynomials and applying a criterion for kernels on the sphere (Lemma 2 and Theorem 3 of the source).

## Remarks

- The proof of the source runs on the sphere, where its criterion for kernels $f(x^\top x')$ applies (Appendix A.4, Lemma 2 and Theorem 3); the source writes the transpose as `x^{T}x'`.
- The source also shows a converse (Remark 5): for a polynomial activation the kernel is not positive definite on the sphere for some input dimensions.
- Positive definiteness makes kernel gradient descent decrease the cost except at critical points; if the cost is convex and bounded below, the limit is a global minimum (Section 3 of the source).
