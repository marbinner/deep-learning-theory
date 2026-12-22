---
type: assumption
aliases: [Coordinate-delocalized initialization]
summary: "No coordinate of the initial weights, of the teacher vectors or of the class means is larger than the inverse square root of the dimension times a small power of it."
axis: [initialization, data]
source: "[[gheissari2025universality]]"
locator: "Definition 1.2"
review: draft
---

There is a small $\zeta \ge 0$ such that every coordinate of the initial first-layer weight vectors, of the planted target directions and of the means of the classes is at most $d^{-1/2+\zeta}$ in absolute value. The vectors themselves have norms of order one.

```quote
In words, for $\zeta$ small, a vector being coordinate-delocalized says its typical coordinate size is roughly $d^{-1/2}$, up to some fluctuations. Observe that for any $\zeta>0$, an i.i.d. vector of order-$1$ norm, and with enough moments on its entries, is coordinate-delocalized with high probability.
```

> [!notation]
> - $\zeta$ — the exponent of the slack: a coordinate may be larger than $d^{-1/2}$ by a factor of $d^\zeta$.

## Remarks

- A Gaussian start with independent coordinates of variance $1/d$ meets the condition for every $\zeta > 0$ with high probability. A start on a coordinate axis does not.
- The results that use it need a bound on $\zeta$: below $1/8$ for the universality theorem of [[gheissari2025universality]], and below $1/2$ for Adam in [[jagannath2026highdimensional]], Proposition 9.2.
- The condition matters where the coordinates are special: for inputs whose noise has independent non-Gaussian coordinates, and for algorithms that rescale each coordinate, such as Adam. For SGD on inputs with isotropic Gaussian noise it changes nothing, because the problem is the same in every rotated basis.
