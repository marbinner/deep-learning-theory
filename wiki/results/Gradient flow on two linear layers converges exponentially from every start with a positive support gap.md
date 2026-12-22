---
type: result
summary: "If the loss of the end-to-end matrix is smooth with a Polyak–Łojasiewicz inequality and the support gap is positive at the start, gradient flow exists for all time and the loss falls exponentially to its infimum."
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2026global]]"
locator: "Theorem 3.1; proof in Appendix C"
assumes: ["[[Deep linear network (definition)]]", "[[Smooth loss of the end-to-end matrix with a Polyak-Lojasiewicz inequality]]", "[[Positive support gap of the initial neuron covariance]]", "[[Gradient flow (definition)]]"]
uses: ["[[Gradient flow on two linear layers closes on the neuron covariance at every width]]", "[[Support gap of the neuron covariance]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target, regime]
about: ["[[Closure of training on a small state]]", "[[Deep linear network]]"]
review: draft
---

Take a [[deep linear network (definition)|linear network]] with $L = 2$ and a [[Smooth loss of the end-to-end matrix with a Polyak-Lojasiewicz inequality|smooth loss $\mathcal{J}$ of the end-to-end matrix with a Polyak–Łojasiewicz inequality]] of constant $\kappa$, started with a [[Positive support gap of the initial neuron covariance|positive support gap]] $\operatorname{gap}(\Gamma_0) > 0$. Then [[gradient flow (definition)|gradient flow]] exists for all time and

$$\mathcal{J}(Z_t) - \mathcal{J}^\star \le \bigl( \mathcal{J}(Z_0) - \mathcal{J}^\star \bigr) \, \mathrm{e}^{-2 \kappa \operatorname{gap}(\Gamma_0) \, t} \qquad \text{for all } t \ge 0 .$$

The weights converge, at the rate $\kappa \operatorname{gap}(\Gamma_0)$ in the Frobenius norm, to weights whose end-to-end matrix is a global minimum of $\mathcal{J}$, and the neuron covariance keeps its rank in the limit.

```quote
Under Assumption 1.1, let $\Sigma_{0}\succeq 0$ be a possibly singular covariance with $g(\Sigma_{0})>0$. Then the solution of (2) is global and satisfies [...] As $t\to\infty$, $\Sigma_{t}\to\Sigma_{\infty}\succeq 0$ with $\operatorname{rank}\Sigma_{\infty}=\operatorname{rank}\Sigma_{0}$ and $\Sigma^{vu}_{\infty}\in\mathcal{S}_{\star}$. The predictor $\Sigma^{vu}$ and any factor realization (as per (1)) converge linearly with rate $\kappa g(\Sigma_{0})$ in Frobenius norm.
```

## Proof

Appendix C of the source. The gap is conserved, because the eigenvalues that define it are those of a matrix whose spectrum the [[Gradient flow on two linear layers closes on the neuron covariance at every width|closed equation of the covariance]] keeps. It bounds the smallest eigenvalue of $W^{(2)}W^{(2)\top}$ plus that of $W^{(1)\top}W^{(1)}$ from below at every time. That sum multiplies the squared gradient of $\mathcal{J}$ in the decay of the loss, and the inequality turns this into an exponential.

## Remarks

- The start need not be balanced, small or large. The rate is the smaller, the smaller the initial weights are: for a covariance $\sigma^2 I$ the gap is $2\sigma^2$.
- For random weights the source shows that a width in proportion to $c + d$, up to a logarithm of the failure probability, keeps a fixed share of the gap of the population (Corollary 3.4). A width below both $c$ and $d$ gives a gap of zero.
- The condition is sufficient. The source gives a start with zero gap that is stationary and not optimal, so it cannot be dropped altogether (Remark 3.2).
