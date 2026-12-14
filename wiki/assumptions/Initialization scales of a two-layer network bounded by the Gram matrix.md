---
type: assumption
summary: The first layer of a two-layer network starts from independent Gaussians of variance omega squared and the second layer from independent signs of magnitude nu, and the product of the two scales is small.
axis: initialization
source: "[[heckel2020early]]"
locator: "Section 3 and Theorem 2"
review: draft
---

A two-layer network of width $k$ starts from independent Gaussian first-layer weights of variance $\omega^2$ and second-layer weights that are independent random signs of magnitude $\nu$,

$$[W^0]_{i,j} \sim \mathcal{N}(0, \omega^2), \qquad [v^0]_i \in \{-\nu, \nu\} \text{ with equal probability},$$

> [!notation]
> - $v^0$ — the second-layer weights at initialization; $[v^0]_i$ is the weight of unit $i$.

with the two scales $\nu, \omega > 0$ trading off the magnitude of the weights of the first and of the second layer. At initialization the output of the network on a unit-norm input is of order $\nu\omega$. The condition of the source is that the two scales are small enough for the network to stay in the overparameterized regime it relates to a linear model:

$$\nu\omega \le \frac{\alpha}{\sqrt{32 \log(2n/\delta)}}, \qquad \nu + \omega \le 1 ,$$

where $\alpha$ is the smallest eigenvalue of the Gram matrix of the training inputs and $\delta$ the probability parameter.

```quote
We choose the weights at initialization $\mathbf{v}^{0},\mathbf{W}^{0}$ as

$\displaystyle[\mathbf{W}^{0}]_{i,j}\sim\mathcal{N}(0,\omega^{2}),\quad[\mathbf{v}^{0}]_{i}\sim\text{Uniform}(\{-\nu,\nu\}).$

(6)

Here, $\omega$ and $\nu$ are parameters that trade off the magnitude of the weights of the first and second layer.
```

> [!notation]
> - $\nu$ — the scale of the second-layer weights at initialization.
> - $\omega$ — the scale of the first-layer weights at initialization.
> - $\alpha$ — the smallest eigenvalue of the Gram matrix of the training inputs.
> - $\delta$ — the probability with which the bound of Theorem 2 holds.

## Remarks

- Both layers are trained. This is what separates the condition from the lazy and the mean-field parameterizations, which fix the scale of one layer to keep the network near its linearization or near a kernel.
- The scales decide which bias-variance tradeoffs the two layers contribute and at which iterations their minima sit, so the condition is on the initialization and not merely a technicality: the source states that whether epoch-wise double descent occurs depends on the initialization (Section 3).
- The width condition of Theorem 2, $k \ge \Omega(n^{10} / (\alpha^{15} \min(\nu,\omega)))$, is a condition on the regime, not on the initialization; the source remarks that the exponents of $n$ and $\alpha$ in it can be improved.