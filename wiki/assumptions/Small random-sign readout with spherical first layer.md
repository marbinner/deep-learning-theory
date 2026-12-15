---
type: assumption
summary: The hidden weights start uniform on the unit sphere and the output weights are independent small random signs, with biases uniform on a symmetric interval.
axis: initialization
source: "[[lee2024neural]]"
locator: "Algorithm 1 and Section 3.1"
review: draft
---

The first-layer weight vectors are initialized independently and uniformly on the unit sphere,

$$w_j^0 \sim \operatorname{Unif}\bigl(\mathbb{S}^{d-1}\bigr),$$

and the output weights are independent signs of a small scale $c_a$,

$$a_j \sim \operatorname{Unif}\{\pm c_a\},$$

where $c_a$ is chosen small enough that the squared loss is dominated by the correlation term. For a general link with generative exponent $p_\star$, the paper takes $c_a = \tilde{\Theta}(d^{-(p_\star-1)/2})$, which does not vanish with $d$ when $p_\star = 1$. The biases are drawn independently and uniformly on $[-C_b,C_b]$, with $C_b$ allowed to grow polylogarithmically in the dimension.

```quote
Algorithm 1 Gradient-based training of two-layer neural network

Input : Step sizes $\eta^{t}$; momentum parameters $\xi^{t}$; training time $T_{1},T_{2}$; $\ell_{2}$ regularization $\lambda$.

1
Initialize $\boldsymbol{w}^{0}_{j}\sim\mathbb{S}^{d-1}(1)$, $a_{j}\sim\mathrm{Unif}\{\pm c_{a}\}$.

[...]

9
Initialize $b_{j}\sim\mathrm{Unif}([-C_{b},C_{b}])$.

10
Phase II: SGD on second-layer parameters
```

> [!notation]
> - $a_j$ — the initial output weight of unit $j$, a sign of scale $c_a$.
> - $c_a$ — the scale of the output weights, chosen small enough that the squared loss is dominated by the correlation term.
> - $p_\star$ — the generative exponent of the link, written `p_*` in the source.
> - $C_b$ — the radius of the uniform interval of the biases.

## Remarks

- The source uses width `N`; this note keeps the wiki's width $m$ in prose. The output weights stay at their small random signs during Phase I, while the first-layer weights are trained.
- The source says that, because the second-layer initialization is small, the squared loss is dominated by its correlation term, so first-layer neurons evolve independently to leading order (Section 3.2 and Appendix B).
- [[Uniform spherical first layer with a fixed random-sign readout]] is the same spherical first layer but with output weights of fixed scale $\pm1$ and no biases; the small scale $c_a$ here is the extra choice of [[lee2024neural]].
