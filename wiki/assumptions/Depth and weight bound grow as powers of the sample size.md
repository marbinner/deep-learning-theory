---
type: assumption
summary: The depth of the network class and the bound on its weights are chosen as powers of the sample size divided by a power of its logarithm, so that the class grows with the data at the rate the bound needs.
axis: regime
source: "[[yang2024rates]]"
locator: "Section 3, Theorem 8"
review: draft
---

The depth $L_n$ of the network class and the weight bound $M_n$ grow with the sample size $n$ as powers of $n/\log^3 n$:

$$L_n \asymp \left(\frac{n}{\log^3 n}\right)^{\frac{d}{2\alpha+d}}, \qquad \left(\frac{n}{\log^3 n}\right)^{\frac{3d+3-2\alpha}{4\alpha+2d}} \lesssim M_n \lesssim \mathrm{Poly}(n),$$

where $d$ is the input dimension, $\alpha$ the smoothness index of the target, $\mathrm{Poly}(n)$ some polynomial in $n$, and $\asymp$ and $\lesssim$ hide constants that depend only on $d$ and $\alpha$. The class is $\mathcal{CNN}(s, J, L_n, M_n)$ with filter size $s$ and $J \ge 6$ channels.

> [!notation]
> - $\mathcal{CNN}$ — the class of zero-padded convolutional networks of filter size $s$, $J$ channels and depth $L_n$ whose weights meet the product bound.
> - $M$ — the bound on the weight constraint $\kappa(\theta)$ of the network class, written $M_n$ when it depends on the sample size.
> - $\kappa(\theta)$ — the weight constraint of the source: the product over the layers of the layer norms, times the norm of the output weights.
> - $\mathrm{Poly}$ — a polynomial in the sample size, with constants that depend only on the dimension and the smoothness.
> - $\alpha$ — the smoothness index of the target, with $0 < \alpha < (d+3)/2$.
> - $s$ — the filter size of the convolutional layers, an integer with $2 \le s \le d$.
> - $J$ — the number of channels of the convolutional layers, with $J \ge 6$.
> - $c_1$ — the constant of the truncation level $B_n = c_1 \log n$ of the estimator.

```quote
Let $\widehat{f}_{n}$ be the estimator defined by (10) with $\mathcal{F}_{n}=\mathcal{CNN}(s,J,L_{n},M_{n})$, where $s\in[2:d]$, $J\geq 6$ and

$$L_{n}\asymp\left(\frac{n}{\log^{3}n}\right)^{\frac{d}{2\alpha+d}},\quad\left(\frac{n}{\log^{3}n}\right)^{\frac{3d+3-2\alpha}{4\alpha+2d}}\lesssim M_{n}\lesssim\,{\rm Poly}\,(n).$$
```

## Remarks

- The condition is on how the hypothesis class grows with the data, not on the data or the target: it is the regime in which the source's learning theorem is stated, and the powers are those that balance the approximation error against the estimation error of the least squares estimator.
- The choice of $L_n$ and $M_n$ is part of the estimator, not of the architecture: the same class with a different growth would give a different rate, and the source does not claim optimality for other choices.
- The source's Theorem 8 states the estimator with the truncation $\pi_{B_n}$ at level $B_n = c_1 \log n$; the truncation does not increase the error because the target is bounded.