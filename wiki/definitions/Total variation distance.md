---
type: definition
kind: quantity
summary: The largest difference between the probabilities that two distributions assign to an event, equal to half the L1 distance between their densities when they have densities.
source: "[[gibbs2002choosing]]"
locator: "Section 2, Total variation distance"
review: draft
---

For two probability measures $\mu$ and $\nu$ on a measurable space, the **total variation distance** is

$$\operatorname{TV}(\mu,\nu) = \sup_{A} \lvert \mu(A) - \nu(A) \rvert = \frac{1}{2} \sup_{\lvert h \rvert \le 1} \left\lvert \int h \,\mathrm{d}\mu - \int h \,\mathrm{d}\nu \right\rvert ,$$

where the first supremum is over measurable events $A$ and the second over measurable functions $h$ with $\lvert h\rvert \le 1$. On a countable space it is

$$\operatorname{TV}(\mu,\nu) = \frac{1}{2} \sum_{\omega} \lvert \mu(\omega) - \nu(\omega) \rvert ,$$

half the $\ell_1$ distance between the two distributions. It takes values in $[0,1]$.

```quote
Definition:

(1)

$\displaystyle d_{TV}(\mu,\nu)$
$\displaystyle:=$
$\displaystyle\sup_{A\subset\Omega}|\ \mu(A)-\nu(A)\ |$

(2)

$\displaystyle=$
$\displaystyle\frac{1}{2}\max_{|h|\leq 1}\left|\int h\ d\mu-\int h\ d\nu\right|$

where $h:\Omega\rightarrow\mbox{I\hskip-1.99997ptR}$ satisfies $|h(x)|\leq 1$. This
metric assumes values in $[0,1]$.
```

> [!notation]
> - $\operatorname{TV}$ — the total variation distance of one probability measure from another.
> - $\mu$, $\nu$ — the two probability measures whose distance is taken.
> - $A$ — a measurable event.
> - $h$ — a measurable function on the space.
> - $\omega$ — an outcome of a countable space.
> - $U$, $V$ — random variables with distributions $\mu$ and $\nu$.

## Remarks

- The source writes the distance `d_TV`; this note writes it $\operatorname{TV}$. Its definition agrees with the source's: it is the supremum over events, which is half the $L^1$ norm between the measures.
- The coupling characterization, $\operatorname{TV}(\mu,\nu) = \inf \mathbb{P}(U \ne V)$ over pairs of random variables with distributions $\mu$ and $\nu$, is stated in the source's Section 2. It is what gives the upper bound of the Wasserstein distance by the diameter times the total variation distance.
- Some authors define total variation as twice this quantity; the source notes this after the formula.
- The total variation distance is a metric and a divergence. It is an [[f-divergence]], with the choice of convex function given there, and it is bounded by the [[Hellinger distance]].
