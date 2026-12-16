---
type: assumption
aliases: [Sparse linear regression with Gaussian noise]
summary: The labels are a sparse linear function of the Gaussian design plus independent Gaussian noise whose scale is divided by the square root of the sample size.
axis: target
source: "[[decleves2026statistical]]"
locator: "Section 2.1, unnumbered display before Eq. (1)"
models: ["[[Diagonal linear network]]"]
review: draft
---

The response vector is

$$y = X \beta^\star + \frac{\sigma}{\sqrt{n}} \varepsilon ,$$

where $\varepsilon \sim \mathcal{N}(0, I_n)$ is independent of $X$, $\sigma \ge 0$, and the target coefficient vector $\beta^\star \in \mathbb{R}^d$ is sparse. Let $\mathcal{S}^\star$ be the set of active coordinates of $\beta^\star$ and let $s := |\mathcal{S}^\star|$ be its number of active coordinates.

> [!notation]
> - $\beta^\star$ — the sparse target coefficient vector of the linear predictor.
> - $\varepsilon$ — the Gaussian noise vector of the labels, in $\mathbb{R}^n$.
> - $\mathcal{S}^\star$ — the support of $\beta^\star$, the set of active coordinates.
> - $s$ — the number of active coordinates of the target.

```quote
$$\textstyle\mathbf{y}=\mathbf{X}\beta^{\star}+\frac{\sigma}{\sqrt{n}}\varepsilon,\qquad\mathbf{X}_{j}\overset{\mathrm{i.i.d.}}{\sim}\mathcal{N}\big(0,\frac{1}{n}I_{n}\big),\qquad\varepsilon\sim\mathcal{N}(0,I_{n}),$$
where $\mathbf{X}_{j}$ denotes the $j$-th column of $\mathbf{X}$, the noise $\varepsilon$ is independent of $\mathbf{X}$, $\sigma\geq 0$ and the target $\beta^{\star}\in\mathbb{R}^{d}$ is sparse. We write
$S^{\star}=\operatorname{supp}(\beta^{\star})$ and $s=|S^{\star}|$.
```

## Remarks

- The source allows $\sigma \ge 0$, so $\sigma = 0$ is the noiseless case of the same condition. The source's noiseless recovery theorem sets $\sigma = 0$.
- The sparse target of [[Sparse target coefficients]] is a different condition, with equal-size entries and a fixed number of them; the condition here allows arbitrary nonzero magnitudes as long as the support is sparse.
- Here $\sigma$ is the standard deviation of the label noise at scale $1$, so the added noise has covariance $(\sigma^2/n) I_n$.
