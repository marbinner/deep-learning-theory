---
type: assumption
summary: Every element of the set belongs to a countable universe, such as the natural numbers or the rationals.
axis: data
source: "[[zaheer2017deep]]"
locator: "Theorem 2"
review: draft
---

Every element of every set under consideration belongs to a countable universe: a set whose elements can be mapped injectively into the natural numbers. Finite universes, and countably infinite ones such as the rationals, meet the condition; the real numbers do not.

```quote
A function $f(X)$ operating on a set $X$ having elements from a countable universe, is a valid set function, i.e., invariant to the permutation of instances in $X$, iff it can be decomposed in the form $\rho\left(\sum_{x\in X}\phi(x)\right)$, for suitable transformations $\phi$ and $\rho$.
```

## Remarks

- Countability is what lets the proof encode a whole set in one number: each element is sent to a distinct power of one quarter, and the sum of those powers is a base-four expansion that names the set. That construction needs no continuity; for some invariant functions on the rationals every sum-decomposition has a discontinuous per-element map (Theorem 3.1 of [[wagstaff2019limitations]]), and with continuous maps a latent dimension below the set size is not enough ([[A sum-decomposition with a latent dimension below the set size is not universal]]).
- A finite universe of any kind is countable, so every dataset of finitely many distinct inputs meets the condition; a continuous input space does not.
- The source states the condition in Theorem 2 and proves the theorem under it in Appendix A.1, where it writes `|\mathfrak{X}|<\aleph_{0}`; this note writes the condition in words, because the wiki declares no symbol for a cardinality.
