---
type: result
summary: Between the lower and upper thresholds the typical critical point of a high-dimensional Gaussian field is a saddle whose index fraction grows with its energy; below the lower threshold it is a local minimum.
rigor: heuristic
provenance: published
source: "[[bray2007statistics]]"
locator: "Eqs. (23)–(34) and the paragraph before Eq. (34)"
assumes: ["[[Gaussian random field with a translation-invariant covariance]]", "[[The number of parameters grows without bound]]"]
independent-of: [data, target, architecture, initialization, algorithm]
quantity: ["[[Complexity of a random landscape]]", "[[Index of a critical point]]"]
about: ["[[Saddle points in high dimensions]]"]
review: draft
---

Let $\mathcal{L}$ be the [[Gaussian random field with a translation-invariant covariance|Gaussian random field]] of [[bray2007statistics]], in $p$ dimensions with [[The number of parameters grows without bound|the number of parameters growing without bound]], and let $e$ be the value of the field at a [[Critical point|critical point]] divided by $p$, so that the critical value is $pe$. The mean number of critical points of energy $pe$ and [[Index of a critical point|index fraction]] $\alpha$ has the exponential rate $\mathcal{C}(e,\alpha)$: it behaves as $\exp\bigl(p\,\mathcal{C}(e,\alpha)\bigr)$ for an explicit rate $\mathcal{C}$. The most probable index fraction at energy $e$ increases with $e$: below a critical energy $e_c$ it is zero, so that the typical critical points of lower energy are local minima, and as the energy rises the typical critical point acquires more and more negative directions, up to an upper threshold above which all critical points are local maxima. A typical critical point between the lower and upper thresholds is therefore a saddle, and the higher its energy the larger the fraction of its directions in which the field falls, until above the upper threshold all critical points are local maxima.

```quote
A study of the p-spin spherical spin glass model [17] has shown
that at energies below a threshold energy almost all critical points
are minima. However, at the threshold energy all indices are equally
probable. In the model studied here there is a similar threshold
energy below which almost all critical points are minima. However, as
this energy is increased the index is concentrated around a well
defined value up to an upper threshold energy beyond which all critical
points are maxima.
```

> [!notation]
> - $e$ — the value of the objective at a critical point divided by the number of parameters, so that the critical value is $pe$; not the accuracy of an estimate.
> - $\alpha$ — the index fraction of a critical point: its index divided by the number of parameters.
> - $\mathcal{C}$ — the complexity of the Gaussian field: the exponential rate of the mean number of critical points of a given energy and index fraction.

## Derivation

In [[bray2007statistics]], Eqs. (2)–(34). The Kac–Rice formula writes the mean number of critical points of a given energy and index as an integral over the eigenvalue density of the Hessian at a point, and the Hessian at a critical point of a Gaussian field, given the value of the field there, is a Gaussian orthogonal ensemble shifted by a diagonal matrix. The eigenvalue density is then the Wigner semicircle, and the constraint on the index fixes its mean through a constrained Coulomb-gas integral that is evaluated at its saddle point. The action gives $\mathcal{C}$, and the saddle point gives the shift of the semicircle as a function of the energy; the index fraction is the mass of the shifted semicircle below zero. Since the shift increases as the energy decreases, the index fraction falls as the energy falls; it vanishes once the whole semicircle lies above zero. The paper states the small-index end of the relation as

$$\alpha\approx\frac{4\sqrt{2}}{3\pi}\left\lvert\frac{e-e_c}{e_c}\right\rvert^{3/2}.$$

## Remarks

- The source writes the dimension `N`, the energy per dimension `$\epsilon$` and the index fraction `$\alpha$`; the wiki writes the number of parameters $p$ and the energy per parameter $e$, and keeps the source's `$\alpha$` as the index fraction. The source's complexity is written `$\Sigma$` there; this note writes it $\mathcal{C}$.
- The source's index fraction is the fraction of negative eigenvalues of the Hessian, which is the [[Index of a critical point|index]] divided by the dimension.
- The calculation is a saddle-point evaluation of the mean number of critical points. The paper does not prove that the mean is attained by a typical field and gives no concentration result; a statement about a typical landscape would need the second moment of the count.
- The field is not the loss of a network. It has no data, target, architecture, initialization or algorithm, and the statement is about the typical landscape of the Gaussian ensemble and no more.
- The thresholds and the monotone relation are the paper's; it also states, for the $p$-spin spherical spin glass of other work, that all indices are equally probable at the threshold energy, a statement it reports and does not derive.
