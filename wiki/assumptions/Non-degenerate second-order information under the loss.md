---
type: assumption
summary: The second-order matrix of the loss at the target, the expectation of the loss derivative at the zero prediction times the input outer product, has rank equal to the number of index directions and a constant condition number.
axis: [target, objective]
source: "[[zhang2026neural]]"
locator: "Assumptions 4 and 5, Section 2"
review: draft
---

Let $\ell(\hat y, y)$ be the loss and write $\varrho_i = \partial_{\hat y}\ell(\hat y, y_i)\big|_{\hat y = 0}$ for its derivative in the prediction at the zero prediction. The label $y_i$ is a function of $Ux_i$ through the [[Multi-index model (definition)|multi-index target]], so $\varrho_i$ is a function of $Ux_i$. Let

$$M = \mathbb{E}\left[ \varrho_i \, x x^\top \right]$$

be the second-order matrix of the loss at the target, and let $\mu_M$ be the ratio of its largest to its smallest non-zero eigenvalue. Then $M$ has rank exactly $r$, the number of index directions of the target, and $\mu_M = \Theta(1)$.

```quote
Recall that $\ell_{i}$ is a function of $y_{i}$ and that $y_{i}$ is itself a function of ${\bm{U}}{\bm{x}}_{i}$. Therefore, $\ell_{i}$ is a function of ${\bm{U}}{\bm{x}}_{i}$ and we conclude that [...] The rank is full, i.e., $\text{rank}({\bm{\Sigma}}_{\ell})=r$. [...] We will denote and track the condition number $\kappa:=\frac{\lambda_{1}}{\lambda_{r}}$ but will still assume $\kappa=\Theta_{d}(1)$.
```

> [!notation]
> - $\varrho$ — the derivative of the loss in the prediction, at the zero prediction, on one training example.
> - $M$ — the second-order matrix of the loss at the target, the expectation of $\varrho_i x x^\top$ over the data.
> - $\mu$ — the condition number of $M$: the ratio of its largest to its smallest non-zero eigenvalue.

## Remarks

- The matrix depends on the target and on the loss together, which is why the condition restricts both parts of the setup. The source writes it as `Σ_ℓ` and its condition number as `κ`; this note writes $M$ and $\mu_M$ because the wiki reserves $\Sigma$ for the covariance of the inputs and the source's letter `κ` already stands for the condition number of the expected Hessian of a target in [[Gradient descent on a two-layer network learns a low-degree polynomial target]].
- The source also assumes that the derivative of the loss at the zero prediction has zero mean, $\mathbb{E}[\varrho_i] = 0$ (Assumption 4), which is not part of this condition and is stated in the result that uses it.
- For the squared loss $\ell(\hat y, y) = (\hat y - y)^2$ the derivative at the zero prediction is $\varrho_i = -2y_i$, so the condition is on the rank and condition number of $\mathbb{E}[y\, x x^\top]$. The source reaches the rank bound $\operatorname{rank}(M) \le r$ through Stein's lemma and integration by parts, which is where the target's expected Hessian enters.
- The source states that the condition is its central assumption and that for one fixed loss it is easy to construct a target for which it fails; it gives a target of two degree-4 Hermite polynomials for which the square loss is degenerate and the Huber loss is not (Section 2.1 and Section 6.2).
