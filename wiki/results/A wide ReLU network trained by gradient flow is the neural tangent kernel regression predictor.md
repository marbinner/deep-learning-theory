---
type: result
summary: A sufficiently wide ReLU network trained to convergence by gradient flow on the squared loss predicts, on any test input, what kernel regression with the limiting neural tangent kernel predicts.
rigor: proved
kind: theorem
provenance: published
source: "[[arora2019exact]]"
locator: "Theorem 3.2"
assumes: ["[[Wide hidden layers]]"]
uses: ["[[Neural tangent kernel (definition)]]", "[[The tangent kernel of a wide network converges to a deterministic limit at initialization]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Let $\varphi$ be the rectified linear activation, $\varphi(u) = \max(0, u)$, let the network have $L$ hidden layers of equal width $m$ with the parameterization of the source, and let $\Theta(X, X) \in \mathbb{R}^{n \times n}$ be the limiting neural tangent kernel evaluated on the $n$ training inputs, with smallest eigenvalue $\lambda_{\min}(\Theta(X, X)) > 0$. Let $f_{\mathrm{nn}}$ be the network output multiplied by a constant $\kappa > 0$, trained by gradient flow on the squared loss to convergence, and let

$$f_{\mathrm{ntk}}(x) = \Theta(x, X)^\top \Theta(X, X)^{-1} y$$

be the kernel regression predictor with the limiting kernel.

If $1/\kappa$ is a polynomial in $1/\varepsilon$ and $\log(n/\delta)$, and $m$ is at least a polynomial in $1/\kappa$, $L$, $1/\lambda_{\min}(\Theta(X, X))$, $n$ and $\log(1/\delta)$, then for every test input $x$ with $\lVert x \rVert = 1$, with probability at least $1 - \delta$,

$$\bigl| f_{\mathrm{nn}}(x) - f_{\mathrm{ntk}}(x) \bigr| \le \varepsilon.$$

> [!notation]
> - $u$ — the argument of the activation function.
> - $\kappa$ — the multiplier on the network output, chosen small so that the output at initialization is close to zero.
> - $\varepsilon$ — the accuracy of the approximation.
> - $\delta$ — the probability with which the bound may fail.
> - $f_{\mathrm{nn}}$ — the trained network output.
> - $f_{\mathrm{ntk}}$ — the kernel regression predictor with the limiting neural tangent kernel.

## Proof

In the source, Appendix F: bound the perturbation of the kernel during training and integrate the difference between the two gradient flows.

## Remarks

- The source writes `\bm{H}^*` for $\Theta(X, X)$ and `\lambda_0` for its smallest eigenvalue; it also writes `\mathrm{poly}` for the polynomial dependence of the width.
- The theorem bounds one test input at a time; a union bound gives the same for finitely many inputs (Section 3).
- The width is required to grow with $n$ and with the inverse smallest eigenvalue, and the network is scaled by $\kappa$; this is not the standard parameterization at unit output scale.
- The source's Theorem 3.1, on which this result rests, needs $\min_l m_l \ge \Omega(L^6\varepsilon^{-4}\log(L/\delta))$ for the kernel at initialization to be close to its limit (Section 3).
