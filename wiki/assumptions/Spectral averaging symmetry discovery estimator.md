---
type: assumption
summary: "The estimator samples group elements, tests whether each reduces held-out error when imposed as an invariance constraint, and fits a spectral-averaging estimator constrained by the retained generating set."
axis: algorithm
source: "[[soleymani2026efficient]]"
locator: "Section 4.3 and Algorithm 3"
review: draft
---

Given a known finite reference group $G$, a parameter $\kappa\in(0,1]$ and a failure probability $\delta\in(0,1)$, the procedure samples
$$N=\Omega\!\left(\frac{\log|G|+\log(1/\delta)}{\kappa}\right)$$
independent uniform elements of $G$. For each sampled candidate $g\in G$, it compares an unconstrained spectral-averaging estimator with one constrained to be invariant under $g$, using a held-out data set; it retains the elements whose invariance constraint reduces the empirical test error, obtaining a candidate generating set $S_{\mathrm{gen}}$. It then returns the spectral-averaging estimator constrained to be invariant under $S_{\mathrm{gen}}$, together with $S_{\mathrm{gen}}$.

```quote
Under this assumption, a uniformly random element $g\sim\mathrm{Unif}(G)$ lies in $H$ with probability $\kappa$. Consequently, by sampling

$\displaystyle N=\Omega\!\left(\frac{\log|G|+\log(1/\delta)}{\kappa}\right)$

independent elements from $G$, we obtain, with probability at least $1-\delta$, a subset of size $\mathcal{O}(\log|H|)$ contained in $H$. Classical results on random Cayley graphs (Alon and Roichman, 1994) imply that such a random subset generates $H$ with high probability.

The remaining question is therefore algorithmic: given a fixed $g\in G$, can we test from data whether $f^{\star}$ is invariant under $g$, i.e.,
whether $f^{\star}(gx)=f^{\star}(x)$ holds almost surely?

Our approach answers this question via a data-driven hypothesis test. For each candidate element $g\in G$, we compare two estimators obtained via spectral averaging: one unconstrained estimator, and one estimator constrained to be invariant under $g$. Using a held-out test set, we evaluate whether imposing the constraint $D(g)f=f$ reduces the empirical test error. Elements for which this constraint leads to improved generalization performance are retained. Collecting such elements yields a candidate generating set for $H$.
```

> [!notation]
> - $G$ — the known finite reference group.
> - $\kappa$ — the lower bound on the index fraction of the unknown subgroup.
> - $\delta$ — the failure probability of the randomized sampling step.
> - $N$ — the number of sampled group elements.
> - $g$ — a sampled group element.
> - $S_{\mathrm{gen}}$ — the retained generating set; the source writes it `S`.
> - $D(g)$ — the matrix representation of $g$ on the finite-dimensional feature space.

## Remarks

- The source writes the retained generating set as `S`; this note writes $S_{\mathrm{gen}}$, because the wiki uses $S$ for the training sample.
- The source says the randomness is used only in the data-independent sampling step; conditioned on the sampled subset, the procedure is deterministic (Theorem 1.2).
