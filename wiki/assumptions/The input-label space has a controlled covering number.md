---
type: assumption
summary: The space of input–label pairs has a doubling dimension, so that every ball of it is covered by a number of balls of half the radius that is at most a fixed power of the ratio of the two radii.
axis: architecture
source: "[[petrache2023approximation]]"
locator: "Section 4, equations (4.5), (4.6) and (4.7), before Proposition 4.1"
review: draft
---

The space $\mathcal{Z}$ of input–label pairs carries a distance, and a class of losses on it is a class of $1$-Lipschitz functions taking values in an interval. The source defines the **doubling dimension** $\mathrm{ddim}$ of a metric space by: every ball of radius $R$ can be covered by at most $2^{\mathrm{ddim}}$ balls of radius $R/2$. A straightforward consequence of this definition is the covering bound (4.5) of the source: every ball of radius $R$ is covered by at most $(2\,\mathrm{diam}/R)^{\mathrm{ddim}}$ balls of radius $R/2$, where $\mathrm{diam}$ is the diameter of the space; the logarithm of the covering number of the loss class then grows like $(\mathrm{diam}/R)^{\mathrm{ddim}}$ up to a constant (equation (4.6)). For a compact manifold with bounded injectivity radius the exponent $\mathrm{ddim}$ is its dimension, and for a cube or a ball in $\mathbb{R}^{d}$ it is $d$ as well.

```quote
If in a metric space $(X,\mathsf{d}_{X})$, every ball of radius $R$ can be covered by at most $\lambda$ balls of radius $R/2$, the space has doubling dimension $\mathsf{ddim}(X)=\log_{2}\lambda$. [...] Now, note that as a straightforward consequence of the definition, there exists a universal $c>0$ such that[30, 31]: [...] $\mathcal{N}(\mathcal{Z},\epsilon)\leq\left(\frac{2\mathsf{diam}(\mathcal{Z})}{\epsilon}\right)^{\mathsf{ddim}(\mathcal{Z})}$.
```

> [!notation]
> - $\mathcal{Z}$ — the space of input–label pairs the transformations act on: $\mathcal{Z} = \mathcal{X} \times \mathcal{Y}$, with the distance the two carry.
> - $\mathrm{diam}$ — the diameter of the space: the largest distance between two of its points.
> - $\mathrm{ddim}$ — the doubling dimension of the space: the exponent of the covering bound, which is the dimension of the space for a compact manifold with bounded injectivity radius.

## Remarks

- This is a condition on the space of input–label pairs and on the losses defined on it, which is what the `axis` of the function class fixes here: no network, activation, width or depth enters, and the class may be any class of losses on $\mathcal{Z}$.
- It is what turns the Dudley entropy integral into a rate: the covering bound of the space goes into the integral of equation (4.2) of the source and gives the $n^{-1/\mathrm{ddim}}$ term of Proposition 4.1.
- It is a metric-entropy condition and not a smoothness condition on the target: [[Source condition on the target]] and [[Noiseless Lipschitz target function]] restrict how the labels arise, and both can hold without it.
- The source applies it to the space of representatives of the orbits of the enforced symmetry, whose dimension $d_0$ is the dimension of $\mathcal{Z}$ less the dimension of the group, so the exponent that the covering controls is what the symmetry lowers.
