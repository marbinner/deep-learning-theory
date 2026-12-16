---
type: definition
kind: quantity
summary: The integral of the squared difference of two densities divided by the second density, a non-symmetric divergence that is infinite when the second distribution vanishes where the first does not.
source: "[[gibbs2002choosing]]"
locator: "Section 2, chi-squared distance"
review: draft
---

Let $\mu$ and $\nu$ be probability measures on a measurable space, with densities $q$ and $q'$ with respect to a common dominating measure $\kappa$. The **chi-squared divergence** of $\mu$ from $\nu$ is

$$\chi^{2}(\mu \Vert \nu) = \int_{\operatorname{supp}(\mu) \cup \operatorname{supp}(\nu)} \frac{(q - q')^{2}}{q'} \,\mathrm{d}\kappa .$$

It is independent of the choice of dominating measure and takes values in $[0,\infty]$. On a countable space it is

$$\chi^{2}(\mu \Vert \nu) = \sum_{\omega \in \operatorname{supp}(\mu) \cup \operatorname{supp}(\nu)} \frac{(\mu(\omega) - \nu(\omega))^{2}}{\nu(\omega)} .$$

```quote
Definition:
if $f$, $g$ are densities of the measures $\mu,\nu$
with respect to a dominating measure $\lambda$,
and $S(\mu),S(\nu)$ are their supports on $\Omega$,

$$d_{\chi^{2}}(\mu,\nu):=\int_{S(\mu)\cup S(\nu)}\frac{(f-g)^{2}}{g}\ d\lambda.$$

This definition is independent of the choice of dominating measure
$\lambda$.
This metric assumes values in $[0,\infty]$.
For a countable space $\Omega$ this reduces
to:

$$d_{\chi^{2}}(\mu,\nu):=\sum_{\omega\in S(\mu)\cup S(\nu)}\frac{(\mu(\omega)-\nu(\omega))^{2}}{\nu(\omega)}.$$
```

> [!notation]
> - $\chi^{2}$ — the chi-squared divergence of one probability measure from another.
> - $\operatorname{supp}$ — the support of a measure.
> - $\mu$, $\nu$ — the two probability measures whose divergence is taken.
> - $q$ — the density of $\mu$ with respect to the dominating measure; $q'$ is the density of $\nu$.
> - $\kappa$ — a common dominating measure of the two distributions.
> - $\omega$ — an outcome of a countable space.

## Remarks

- The source writes the divergence `d_{\chi^2}(\mu,\nu)` and the densities `f` and `g`; this note writes $\chi^2(\mu\Vert\nu)$ and $q$, $q'$ so that the second argument is the distribution in the denominator, as in the source. It is not symmetric, and the order of the arguments differs between authors, as the source warns.
- The denominator is the second argument's density. Thus $\chi^2(\mu\Vert\nu)$ is an [[f-divergence]], with convex function that squares the difference of its argument from one.
- The source's Section 3 bounds it from the Hellinger distance, total variation distance and relative entropy; the bounds against total variation and relative entropy are stated in [[The chi-squared divergence bounds total variation from above]] and [[The chi-squared divergence bounds relative entropy from above]], while the bound against the Hellinger distance is not stated as a separate note on this page.
