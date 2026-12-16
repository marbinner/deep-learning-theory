---
type: result
summary: The Wasserstein distance of order one is at most the diameter times total variation, and on a finite space at least the smallest distance between distinct points times total variation.
rigor: proved
kind: theorem
provenance: published
source: "[[gibbs2002choosing]]"
locator: "Theorem 4"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Wasserstein distance of order one]]", "[[Total variation distance]]"]
about: ["[[Divergences between distributions]]"]
review: draft
---

Let $\mu$ and $\nu$ be probability measures on a metric space $(\mathcal{M}, \rho)$ of finite diameter $D$. Then their [[Wasserstein distance of order one]] and [[Total variation distance]] satisfy

$$W_1(\mu,\nu) \le D\,\operatorname{TV}(\mu,\nu).$$

If $\mathcal{M}$ is finite and $\delta$ is the smallest distance between two distinct points of $\mathcal{M}$, then also

$$\delta\,\operatorname{TV}(\mu,\nu) \le W_1(\mu,\nu).$$

```quote
#### Theorem 4 .

The Wasserstein metric and the total variation
distance satisfy the following relation:

$$d_{W}\leq\mbox{\rm{diam}}(\Omega)\cdot d_{TV}$$

where $\mbox{\rm}{diam}(\Omega)=\sup\{d(x,y):x,y\in\Omega\}$.
If $\Omega$ is a finite set, there is a bound the other way.
If $d_{\min}=\min_{x\neq y}d(x,y)$ over distinct pairs of
points in $\Omega$,
then

(7)

$$d_{\min}\cdot d_{TV}\leq d_{W}.$$
```

> [!notation]
> - $D$ — the diameter of the metric space: the largest distance between two of its points.
> - $\delta$ — on a finite space, the smallest distance between two distinct points.


> [!notation]
> - $\mu$, $\nu$ — the two probability measures whose distance is taken.

## Proof

In the source, by the coupling characterizations of both distances and the pointwise bounds of the metric by the indicator that two coupled points differ.

## Remarks

- The source writes the space as `\Omega`, the metric as `d`, the diameter as `diam(\Omega)`, the minimum distance as `d_{\min}` and the Wasserstein distance as `d_W`; here they are $\mathcal{M}$, $\rho$, $D$, $\delta$ and $W_1$, because $\Omega$ denotes order of growth in the wiki, $d$ the input dimension, and $W_1$ is the distance of order one defined in [[Wasserstein distance of order one]].
- The source notes that without bounded diameter the upper bound fails, and that on an infinite set the lower bound has no analogue: the Wasserstein distance can go to zero while total variation stays at one.
