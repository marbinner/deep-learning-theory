---
type: definition
kind: quantity
summary: The square root of the integral of the squared difference between the square roots of two densities, a bounded symmetric distance between distributions.
source: "[[gibbs2002choosing]]"
locator: "Section 2, Hellinger distance"
review: draft
---

Let $\mu$ and $\nu$ be probability measures on a measurable space, with densities $q$ and $q'$ with respect to a common dominating measure $\kappa$. The **Hellinger distance** is

$$\mathrm{H}(\mu,\nu) = \left(\int (\sqrt{q} - \sqrt{q'})^{2} \,\mathrm{d}\kappa\right)^{1/2} = \left(2\left(1 - \int \sqrt{q q'} \,\mathrm{d}\kappa\right)\right)^{1/2}.$$

It does not depend on the choice of dominating measure and takes values in $[0,\sqrt{2}]$. On a countable space it is

$$\mathrm{H}(\mu,\nu) = \left(\sum_{\omega} \left(\sqrt{\mu(\omega)} - \sqrt{\nu(\omega)}\right)^{2}\right)^{1/2}.$$

```quote
Definition:
if $f$, $g$ are densities of the measures $\mu,\nu$
with respect to a dominating measure $\lambda$,

$$d_{H}(\mu,\nu):=\left[\int_{\Omega}(\sqrt{f}-\sqrt{g})^{2}\ d\lambda\right]^{1/2}=\left[2\left(1-\int_{\Omega}\sqrt{fg}\ d\lambda\right)\right]^{1/2}.$$
```

> [!notation]
> - $\mathrm{H}$ — the Hellinger distance of one probability measure from another.
> - $\mu$, $\nu$ — the two probability measures whose distance is taken.
> - $q$ — the density of $\mu$ with respect to the dominating measure; $q'$ is the density of $\nu$.
> - $\kappa$ — a common dominating measure of the two distributions.
> - $\omega$ — an outcome of a countable space.

## Remarks

- The source writes the distance `d_H` and the densities `f` and `g`; this note writes $\mathrm{H}$ and $q$, $q'$ because $f$ is the function a model computes throughout the wiki and the letter g is used for the convex function of an f-divergence here.
- The source notes that some texts introduce a factor $\sqrt{2}$ to normalize the range to $[0,1]$, and others call the square of this distance the Hellinger distance. This wiki follows the source: $\mathrm{H}$ is a metric on $[0,\sqrt{2}]$, and its square is an [[f-divergence]].
- The quantity $1 - \mathrm{H}(\mu,\nu)^{2}/2$ is the Hellinger affinity. The source notes that for product measures it multiplies over the components, and that the square of the distance is subadditive over product components (Section 2).
