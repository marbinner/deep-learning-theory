---
type: assumption
summary: "The width of the two-layer physics-informed neural network is large enough that the Gram matrix at initialization is close to its limit: polynomial in the dimension and in the logarithm of the sample size over the failure probability."
axis: regime
source: "[[xu2024convergence]]"
locator: "Theorem 3.12"
review: draft
---

The width $m$ of the two-layer physics-informed neural network satisfies

$$m = \Omega\left( \frac{d^{8}}{\lambda_0^{2}} \log\left( \frac{n_{\mathrm{in}} + n_{\mathrm{b}}}{\delta} \right) \max\left\{ \eta^{4} d^{2} \log\left( \frac{n_{\mathrm{in}} + n_{\mathrm{b}}}{\delta} \right) \frac{1}{\lambda_0^{2}} \left( \log\left( \frac{m}{\delta} \right) \right)^{2}, \; \frac{\eta^{2} \left( \log\left( \frac{m}{\delta} \right) \right)^{6} \log\left( \frac{n_{\mathrm{in}} + n_{\mathrm{b}}}{\delta} \right)}{\lambda_0^{2}} \right\} \right)$$

as the source's Theorem 3.12 states it, with $d$ the input dimension, $n_{\mathrm{in}}$ and $n_{\mathrm{b}}$ the numbers of interior and boundary sample points, $\lambda_0$ the smallest eigenvalue of the limiting Gram matrix, $\eta$ the learning rate and $\delta$ the failure probability. Up to the factors that are logarithmic in these quantities, the width is polynomial in the dimension and in $\log((n_{\mathrm{in}} + n_{\mathrm{b}})/\delta)$.

```quote
Under Assumption 2.1 for the activation function and the non-parallel condition in Lemma 3.2 for the training samples, we have that with probability at least $1-\delta$ over the random initialization, the implicit gradient descent algorithm satisfies that for all $k\in\mathbb{N}$ [...] and $\eta$ can be chosen arbitrarily.
```

> [!notation]
> - $\lambda_0$ — the smallest eigenvalue of the limiting Gram matrix of the network at initialization, as the source's Lemma 3.3 defines it.
> - $\delta$ — the failure probability of the bound: the convergence holds with probability at least $1 - \delta$.
> - $n_{\mathrm{in}}$, $n_{\mathrm{b}}$ — the numbers of interior and boundary sample points of the training loss; the source writes them `n_1` and `n_2`.

## Remarks

- The source states the requirement as the width condition of its Theorem 3.12; its Remark 3.14 notes that the dependence on the dimension $d$ is polynomial and strict when $d$ is large, because the loss of a physics-informed neural network carries the derivatives of the network, and that it could be removed by a rescaled initialization.
- The source contrasts this requirement with the polynomial-in-$n$ width requirement of the gradient-descent analyses of the literature for both regression and physics-informed neural networks (its Remark 3.14 and Section 1.1): logarithmic in the sample size instead of polynomial.
- The condition is a lower bound on the width for the theorem to hold, not a claim that smaller widths fail; the source proves nothing at smaller widths.