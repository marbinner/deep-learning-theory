---
type: assumption
summary: The target is a continuous permutation-invariant function on sets of real numbers.
axis: target
source: "[[wagstaff2019limitations]]"
locator: "Theorem 4.1"
review: draft
---

The target is a continuous permutation-invariant function on sets of $N$ real numbers: it does not change when the entries are permuted, and its elements are real numbers rather than vectors in $\mathbb{R}^d$.

```quote
Let $M>N\in\mathbb{N}$. Then there exist permutation invariant continuous functions $f:\mathbb{R}^{M}\to\mathbb{R}$ which are not continuously sum-decomposable via $\mathbb{R}^{N}$.
```

> [!notation]
> - $N$ — the number of elements of a set.
> - $q$ — the latent dimension: the dimension of the latent space.

## Remarks

- This is the case $d=1$ of [[Continuous permutation-invariant target]]; it is a condition of its own because the theorem's domain is sets of real numbers, and the page does not extend the bound to sets of vectors in $\mathbb{R}^d$.
- The source writes the set size as `M` and the latent dimension as `N`; this wiki writes the set size as $N$ and the latent dimension as $q$.
