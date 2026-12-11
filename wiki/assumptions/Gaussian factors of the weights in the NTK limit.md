---
type: assumption
summary: Each weight matrix is written as a standard Gaussian factor divided by the square root of the width, and each bias is standard Gaussian, so that the network is in the neural tangent parametrization.
axis: initialization
source: "[[yang2020tensor]]"
locator: "Corollary 7.3"
review: draft
---

Each weight matrix $W$ of the network is factored as $W = \omega/\sqrt{m}$, where $m$ is the width of its input side and the entries of $\omega$ are independent draws from $\mathcal{N}(0, \sigma_\omega^2)$; each bias vector has independent entries drawn from $\mathcal{N}(0, \sigma_b^2)$, for some scales $\sigma_\omega, \sigma_b \ge 0$.

```quote
as its widths go to infinity and each of its factored weights $\omega$ and biases $b$ are randomly initialized as $\omega_{\alpha\beta}\sim\mathcal{N}(0,\sigma_{\omega}^{2}),b_{\alpha}\sim\mathcal{N}(0,\sigma_{b}^{2})$ for some $\sigma_{\omega},\sigma_{b}\geq 0$.
```

> [!notation]
> - $\omega$ — the untrained factor of a weight matrix: $W = \omega/\sqrt{m}$.

## Remarks

- This is the [[NTK parameterization]] written for an architecture of any kind: the source does not restrict it to a multilayer perceptron.
- The factor is what the tangent kernel is differentiated with respect to, and the limit of the kernel does not depend on the width once the weights are written this way.
