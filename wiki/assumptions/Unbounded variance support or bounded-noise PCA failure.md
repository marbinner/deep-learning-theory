---
type: assumption
summary: "The coordinate noise variance law either has unbounded support or satisfies the bounded-noise conditions that make PCA fail to align with the spike."
axis: data
source: "[[medina2026hidden]]"
locator: "Theorem 3.1"
review: draft
---

In addition to the Gaussian latent and spike distributions and the mean-one variance law of [[Gaussian latent spike and coordinate noise in the heteroskedastic spiked model]], either the support of the coordinate variance law is unbounded or the conditions of [[Bounded-noise PCA failure]] hold.

```quote
If, additionally, the variance support is unbounded or the bounded-noise conditions (A3) hold, then unmasked linear reconstruction (PCA) has $\theta_{\bm{u}^{\star}}^{2}\to 0$ in probability for every fixed $\alpha>0$.
```

## Remarks

- This is the disjunction under which the PCA-failure half of Theorem 3.1 of [[medina2026hidden]] is stated; the recovery half does not require it.
- The two branches are alternatives: the unbounded support branch and the bounded-noise conditions of [[Bounded-noise PCA failure]] each imply PCA failure.
