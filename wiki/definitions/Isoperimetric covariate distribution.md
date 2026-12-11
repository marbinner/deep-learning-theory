---
type: definition
kind: property
axis: [data]
summary: A distribution of the inputs on which every bounded Lipschitz function concentrates around its mean at a rate that grows with the dimension.
source: "[[bubeck2023universal]]"
locator: "Definition 1.1"
review: draft
---

A distribution $\mu$ of the inputs in $\mathbb{R}^d$ satisfies **$c$-isoperimetry** when for every bounded function $f$ with [[Lipschitz constant]] $\mathrm{Lip}(f)$ and every $s \ge 0$,

$$\mathbb{P}\left(\lvert f(x) - \mathbb{E}[f] \rvert \ge s\right) \le 2\exp\left(-\frac{d s^2}{2c\,\mathrm{Lip}(f)^2}\right),$$

where $x$ is drawn from $\mu$. The constant $c$ is part of the condition: the smaller it is, the stronger the concentration.

```quote
A probability measure $\mu$ on $\mathbb{R}^{d}$ satisfies $c$-isoperimetry if for any bounded $L$-Lipschitz $f:\mathbb{R}^{d}\to\mathbb{R}$, and any $t\geq 0$,

$$\mathbb{P}[|f(x)-\mathbb{E}[f]|\geq t]\leq 2e^{-\frac{dt^{2}}{2cL^{2}}}.$$
```

> [!notation]
> - $c$ — the isoperimetry constant of the distribution: the number in the exponent, larger for a weaker concentration.
> - $s$ — a deviation, a nonnegative number.
> - $\mu$ — the distribution of the inputs.

## Remarks

- The source writes the deviation `t` and the Lipschitz constant `L`. This note writes $s$ and $\mathrm{Lip}(f)$, because $t$ is the training time and $L$ the depth in the wiki.
- The distributions that satisfy the condition with a constant of order one include the Gaussian $\mathcal{N}(0, I_d/d)$, the uniform distribution on a sphere or a hypercube normalized to have diameter one, strongly log-concave measures, and manifolds of positive Ricci curvature, as the source lists in Section 1.3. The source's theorems also apply to distributions that are a mixture of such distributions, which is the form in which they use the property; the paper does not claim that the mixture itself satisfies $c$-isoperimetry, and the number of components enters the theorem's condition on the sample size, Eq. (2.10), rather than the bound.
- The condition is about the concentration of every Lipschitz function, not about the distribution being Gaussian: it is a property of the geometry of the space, and the source argues that it is the feature of high dimension that makes smooth fitting expensive.
