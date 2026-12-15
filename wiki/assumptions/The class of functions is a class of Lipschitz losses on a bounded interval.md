---
type: assumption
summary: The class of functions is the class of $1$-Lipschitz losses on the space of input–label pairs, taking values in a fixed bounded interval.
axis: architecture
source: "[[petrache2023approximation]]"
locator: "Section 4, before equation (4.3), and the start of Section 6"
review: draft
---

The function class is not given by a network: it is a class of functions on the space $\mathcal{Z}$ of input–label pairs, composed of $1$-Lipschitz functions in the supremum distance that take values in a fixed interval of half-width $\mathrm{loss}$ around zero. Every such class is a metric space in the supremum distance, its covering number is bounded by that of $\mathcal{Z}$ (equation (4.3) of the source), and it is this bound, and not a count of parameters, that decides how much data the class needs.

```quote
In (4.2) we use the cover numbers of $\mathcal{F}$ in supremum distance, i.e. the distance between two functions $f,g\in\mathcal{F}$, $\|f-g\|_{\infty}:=\sup_{z\in\mathcal{Z}}|f(z)-g(z)|$). [...] functions on $\mathcal{Z}$ with values in an interval $[-M/2,M/2]$, for a centralizable33 [...] metric space $\mathcal{Z}$, the following holds [...] $\mathcal{N}(\mathcal{Z},2\epsilon)\leq\log_{2}\mathcal{N}(\mathcal{F},\epsilon,\|\cdot\|_{\infty})\leq\log_{2}\left(\frac{M}{\epsilon}+1\right)+\mathcal{N}(\mathcal{Z},\epsilon/2)$.
```

> [!notation]
> - $\mathcal{Z}$ — the space of input–label pairs the transformations act on: $\mathcal{Z} = \mathcal{X} \times \mathcal{Y}$, with the distance the two carry.
> - $\mathrm{loss}$ — the half-width of the interval the losses take; the source takes it to be $\mathrm{loss}/2$ in Section 4 and $\mathrm{loss}$ in Theorem 6.1, and writes it with the letter the wiki reserves for a bound on loss values.

## Remarks

- The axis is the function class because that is what the source restricts: the theorem says what a class of this shape costs in estimation error, and says nothing about how it is built. A group-equivariant network is one way to obtain such a class, but no width, depth or activation enters, and the bound is the same for every class with these two properties.
- The class is a Lipschitz class rather than a parametric one, so its complexity is measured by covering numbers of the input–label space. [[The input-label space has a controlled covering number]] is what turns those into a rate in the sample size.
- Restricting to the transformations that hold to within an allowed equivariance error replaces this class by the restrictions of its members to a set of orbit representatives, which is again a Lipschitz class on a smaller space; the covering number of that space is what the gain of the symmetry multiplies.
- The interval is what makes the class bounded, so that the concentration inequality (4.1) of the source applies; a loss class that is Lipschitz but unbounded is outside it.
