---
type: assumption
summary: The target has a density whose L1 distance to its own Gaussian smoothing grows at most like a power of the noise scale.
axis: data
source: "[[gao2026local]]"
locator: "Assumption 2.2"
review: draft
---

The target $P$ has a density $g$ whose distance to its own Gaussian smoothing of scale $\sigma$ is at most $L_0 \sigma^\beta$ for every $\sigma \in (0, 1]$:

$$\lVert g * \mathrm{Gauss} - g \rVert_1 \le L_0\, \sigma^\beta ,$$

where $\mathrm{Gauss}$ is the density of $\mathcal{N}(0, \sigma^2 I_d)$ at the same scale $\sigma$ as the bound and $*$ is convolution.

```quote
Assumption 2.2 (Gaussian smoothing bias).

For fixed $\beta\in(0,2]$ and $L_{0}>0$, the target has a density $p$ satisfying [...]

$\|p*\varphi_{\sigma^{2}}-p\|_{1}\leq L_{0}\sigma^{\beta},\qquad\sigma\in(0,1].$ [...]
```

> [!notation]
> - $P$ — the target distribution: the law of one observation of the data, a probability law on $\mathbb{R}^d$.
> - $g$ — the density of the target distribution, with respect to Lebesgue measure. The source writes it `p`; the wiki reserves $p$ for the number of trainable parameters.
> - $\mathrm{Gauss}$ — the density of the Gaussian $\mathcal{N}(0, \sigma^2 I_d)$ at the scale $\sigma$ of the bound: the target convolved with a standard Gaussian of variance $\sigma^2$. The source writes it `$\varphi_{\sigma^2}$`; the wiki reserves $\varphi$ for the activation function, so this note gives the density an upright name.
> - $\beta$ — the order of the smoothing bias: the exponent of the noise scale in the bound.
> - $L_0$ — the constant of the smoothing bias bound.
> - $s$ — the order of the Hölder smoothness of the density on the cube, greater than two. The integer order of the derivatives that the Hölder norm bounds is one below the ceiling of $s$.

## Remarks

- The source writes the density `p` and the norm as `\| \cdot \|_1`; this note writes the density $g$, because the wiki reserves $p$ for the number of trainable parameters, and keeps the norm and the convolution `*` as the source writes them. Convolution is the operation that maps a point to the integral over the second argument of the product of one function evaluated at that point minus the argument with the other function evaluated at the argument.
- The quantity $\lVert g * \mathrm{Gauss} - g \rVert_1 / 2$ is the total variation distance between $g$ and its smoothing, so the assumption bounds the bias that stopping a diffusion sampler at scale $\sigma$ pays: the sampler's output is close to the smoothed target, and this is the price of that smoothing.
- The condition restricts the target alone. It says nothing of the tail of $P$ beyond what having a density with this smoothing property implies, and the results that use it state [[Sub-Gaussian target distribution]] separately.
- A density that is Hölder smooth of order $s$ on all of $\mathbb{R}^d$ satisfies the condition with $\beta = \min(s, 2)$; the source notes that smoothness on a bounded domain alone does not imply an $O(\sigma^s)$ bias for $s > 1$, because Gaussian smoothing carries mass across the boundary of the domain (Section 1.2).