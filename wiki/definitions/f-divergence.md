---
type: definition
kind: quantity
summary: A family of divergences between probability distributions built from a convex function, containing the Kullback-Leibler divergence, the chi-squared divergence, the total variation distance and the square of the Hellinger distance.
source: "[[gibbs2002choosing]]"
locator: "Section 2, Eq. (4)"
review: draft
---

Let $\mu$ and $\nu$ be probability distributions on a countable space, and let $g$ be a convex function on the nonnegative reals. The **f-divergence** from $\mu$ to $\nu$ is

$$D_{g}(\mu \Vert \nu) = \sum_{\omega} \nu(\omega)\, g\!\left(\frac{\mu(\omega)}{\nu(\omega)}\right).$$

With $g(u) = (u-1)^2$ it is the [[Chi-squared divergence|chi-squared divergence]], with $g(u) = u\log u$ it is the [[Kullback-Leibler divergence]], with $g(u) = \lvert u-1\rvert/2$ it is the [[Total variation distance]], and with $g(u) = (\sqrt{u}-1)^2$ it is the square of the [[Hellinger distance]].

```quote
We remark that several distance notions in this section are
instances of a family of distances known as
$f$-divergences [csiszar]. For any convex
function $f$, one may define

(4)

$$d_{f}(\mu,\nu)=\sum_{\omega}\nu(\omega)f(\frac{\mu(\omega)}{\nu(\omega)}).$$

Then choosing $f(x)=(x-1)^{2}$ yields $d_{\chi^{2}}$, $f(x)=x\log x$
yields $d_{I}$, $f(x)=|x-1|/2$ yields $d_{TV}$, and
$f(x)=(\sqrt{x}-1)^{2}$ yields $d_{H}^{2}$.
```

> [!notation]
> - $D_{g}$ — the f-divergence from one distribution to another with convex function $g$.
> - $\mu$, $\nu$ — the two probability distributions whose divergence is taken.
> - $g$ — a convex function of the ratio of the two probabilities.
> - $\omega$ — an outcome of the countable space.
> - $u$ — the nonnegative argument of the convex function.

## Remarks

- The source writes the convex function as `f`; this note writes it $g$ because $f$ is the function a model computes throughout the wiki. The source's `d_TV`, `d_I`, `d_chi^2` and `d_H` are the total variation distance, the Kullback-Leibler divergence, the chi-squared divergence and the Hellinger distance here.
- The source defines the family on a countable space in the displayed formula; its choices of the convex function reproduce the divergences in the wiki with the normalizations of their definitions: total variation has the factor one half, and the Hellinger function yields the square of the distance.
- The source notes that this is a family of distances studied in detail by Csiszár, and that several of the metrics of its Section 2 are instances.
