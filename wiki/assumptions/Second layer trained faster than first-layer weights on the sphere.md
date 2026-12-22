---
type: assumption
summary: "Both layers of a two-layer network follow gradient flow at once, the first on the unit sphere and the second faster by a large constant factor."
axis: algorithm
source: "[[gerbelot2026singular]]"
locator: "Eqs. (2.6) and (2.7), Section 2"
review: draft
---

Both layers of a two-layer network $f(x) = \frac1m \sum_{j} a_j \varphi(w_j^\top x)$ with unit vectors $w_j$ follow a gradient flow at the same time, at different speeds. For a small $\varepsilon > 0$ and the population loss $R$,

$$\frac{\mathrm{d} a_j}{\mathrm{d}t} = - \frac{m}{\varepsilon} \, \frac{\partial R}{\partial a_j} , \qquad \frac{\mathrm{d} w_j}{\mathrm{d}t} = - m \, (I_d - w_j w_j^\top) \, \nabla_{w_j} R .$$

The projection keeps each $w_j$ on the unit sphere. The second layer is faster by the factor $1/\varepsilon$, and the unit of time is that of the first layer.

```quote
Additionally, the relative training speed between the first and second layer weights is tuned with a perturbative parameter $\varepsilon>0$, understood as small, as follows [...] Thus, as $\varepsilon$ becomes small, the second layer weights are tuned progressively faster than the first layer ones.
```

> [!notation]
> - $a_j$ — the second-layer weight of unit $j$.
> - $\varepsilon$ — the ratio of the training speed of the first layer to that of the second.
