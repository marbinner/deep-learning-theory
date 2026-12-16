---
type: assumption
summary: The input is a continuous square-integrable signal on the whole space, not a signal on the discrete infinite grid.
axis: data
source: "[[bietti2019inductive]]"
locator: "Section 4"
review: draft
---

The input is a continuous signal on $\mathbb{R}^d$ whose square is integrable over the whole space, not a signal on the discrete infinite grid $\ell^2(\mathbb{Z}^d)$.

```quote
In order to properly define deformations, we consider continuous signals $x(u)$ in $L^{2}({\mathbb{R}}^{d})$ instead of $\ell^{2}({\mathbb{Z}}^{d})$
(i.e., we have $\|x\|^{2}:=\int\|x(u)\|^{2}du<\infty$),
following [11, 35].
```

> [!notation]
> - $\mathbb{Z}$ — the integers: the positions of the discrete grid.

## Remarks

- The source makes this restriction in Section 4, before stating Proposition 12, so that a deformation is a diffeomorphism of $\mathbb{R}^d$ and the kernel mapping is defined on continuous signals.
