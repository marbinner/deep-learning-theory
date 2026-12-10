---
type: assumption
aliases: [Canonical sparsity models, Sparse signal models of compressed sensing]
summary: "The signal has at most a fraction rho of its entries nonzero, of one of three canonical kinds: nonnegative, signed, or bounded in [-1, 1]."
axis: target
source: "[[donoho2009message]]"
locator: "Sections I-A, I-B"
frameworks: ["[[Approximate message passing]]"]
review: draft
---

The signal $x^\star \in \mathbb{R}^N$ of the linear measurement model has at most $k$ entries that are not at the boundary of its support — nonzero for $\chi \in \{+, \pm\}$, in the interior $(-1, 1)$ for $\chi = \Box$ — with $k/n \to \rho$ and $n/N \to \delta$ as $n, N \to \infty$, and belongs to one of three canonical models: $\chi = {+}$, nonnegative entries; $\chi = {\pm}$, arbitrary signed entries; $\chi = {\Box}$, all entries in $[-1, 1]$ with at most $k$ in the interior. The source studies these three; the distribution of the nonzero entries is arbitrary subject to the prescribed sparsity and bounded second moment, and Proposition I.2 of the source proves that the state-evolution threshold does not depend on it for these three models.

```quote
${+}$: $x_{0}$ is nonnegative, with at most $k$ entries different from $0$. [...] ${\pm}$: $x_{0}$ has as many as $k$ nonzero entries. [...] ${\Box}$: $x_{0}\in[-1,1]^{N}$, with at most $k$ entries in the interior $(-1,1)$.
```

> [!notation]
> - $N$ — the number of unknowns of the measurement model: the length of the signal $x^\star$.
> - $\rho$ — the sparsity in the large-system limit: the number of nonzero coefficients of the signal per measurement.
> - $U$ — a draw from the distribution of the entries of the signal, as a random variable; the source writes it $X$.
> - $\delta$ — the undersampling fraction $n/N$, held fixed as $n, N \to \infty$ ([[proportional asymptotics]]).
> - $\chi$ — the signal model: $+$ for nonnegative, $\pm$ for signed, $\Box$ for entries bounded in $[-1, 1]$ ([[Canonical sparsity models of compressed sensing]]).

## Remarks

- The sparsity is measured per measurement, $k/n$, not per unknown: the number of nonzeros grows linearly with the number of measurements, which is what makes the threshold a constant $\rho$ in the large-system limit.
- The source's Proposition I.2 proves the state-evolution threshold independent of the distribution of the nonzero coefficients for these three models; the threshold is a large-system limit object that depends on the ratios $\delta$ and $\rho$, not on the finite $k$, $n$, $N$.
- This note does not say the nonzeros are of equal size: the equal-magnitude sparse target of [[Sparse target coefficients]] is a different condition of a different model.