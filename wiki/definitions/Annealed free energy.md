---
type: definition
kind: quantity
summary: "The free energy per parameter with the partition function averaged over the sample before the logarithm is taken."
source: "[[zdeborova2016statistical]]"
locator: "Section II.5.1, Eq. (51)"
uses: ["[[Free energy density]]"]
review: draft
---

Let a model have $p$ parameters, a partition function $Z_n(\beta)$ at inverse temperature $\beta$, and a training sample of $n$ examples drawn from a distribution $\mathcal{D}$, with $n/p$ fixed. The **annealed free energy** of the ensemble is

$$\Phi_{\mathrm{a}}=\lim_{p\to\infty}-\frac{1}{\beta p}\log\mathbb{E}\left[Z_n(\beta)\right],$$

where the expectation is over the training sample: the partition function is averaged first, and the logarithm is taken after. It is not the same quantity as the [[quenched free energy]], in which the logarithm comes first.

```quote
The computation of the quenched free energy is in
general still very difficult and remains a problem at the core of studies in statistical physics of
disordered systems.
It is much easier to consider the so-called annealed
average, one simply averages the partition sum and only then
takes the logarithm

$$f_{\textrm{annealed}}=-\frac{1}{N\beta}\log{[Z]}.$$

(51)

This is a very different computation, and of course there is no reason for it to be equal to the quenched computation.
```

> [!notation]
> - $\Phi_{\mathrm{a}}$ — the annealed free energy: minus the logarithm of the average partition function, divided by the inverse temperature and the number of parameters.

## Remarks

- The source writes the number of variables as `` `N` ``, the average over the disorder as `` `[\cdot]` ``, and the quantity as `` `f_{\textrm{annealed}}` ``; this note writes $p$, $\mathbb{E}$ and $\Phi_{\mathrm{a}}$ for the same reasons as [[quenched free energy]].
- The source notes that the annealed average is not the free energy of a typical sample, because the partition function is exponentially large in the number of variables and its average can be dominated by rare realizations with a very large partition function; it gives an example in which the quenched density is $2$ and the annealed one is $1$ (Section II.5.1, Eq. (53)).
- It is nevertheless useful: the source calls it a good approximation in some cases and a convenient tool for proving theorems, and says that it is the correct average when the disorder changes quickly on the timescale of the changes of the configuration (Section II.5.1).
- The annealed free energy is at most the quenched one, by the concavity of the logarithm: see [[The annealed free energy is at most the quenched free energy]].