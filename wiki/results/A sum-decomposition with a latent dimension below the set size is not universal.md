---
type: result
summary: If the latent dimension of a continuous sum-decomposition is smaller than the number of elements, some continuous permutation-invariant function on sets of that size is not represented by it.
rigor: proved
kind: theorem
provenance: published
source: "[[wagstaff2019limitations]]"
locator: "Theorem 4.1"
assumes: ["[[Continuous permutation-invariant target on sets of real numbers]]", "[[Sum-decomposition architecture]]"]
independent-of: [data, initialization, objective, algorithm, regime]
excludes: ["[[Universality of a symmetric architecture]]"]
about: ["[[Universality of invariant and equivariant networks]]"]
review: draft
---

Let $N$ be the number of elements of the set and let $q<N$ be the latent dimension of a [[Sum-decomposition architecture]]. Then there is a [[Continuous permutation-invariant target on sets of real numbers|continuous permutation-invariant function]] on sets of $N$ real numbers that is not continuously sum-decomposable through $\mathbb{R}^q$: no continuous per-element map into $\mathbb{R}^q$ and no continuous output map from it represent the function.

```quote
Let $M>N\in\mathbb{N}$. Then there exist permutation invariant continuous functions $f:\mathbb{R}^{M}\to\mathbb{R}$ which are not continuously sum-decomposable via $\mathbb{R}^{N}$.
```

## Proof

Theorem 4.1 of [[wagstaff2019limitations]]. If a continuous sum-decomposition of the maximum existed, the map that sends an ordered tuple to the sum of its per-element features would be a continuous injection from the ordered $N$-tuples of real numbers into $\mathbb{R}^q$, because the source's Lemma 4.2 shows this for a decomposition of the maximum. No continuous injection exists from a higher- into a lower-dimensional Euclidean space, so the maximum has no such decomposition, and it is the function the theorem exhibits. The source's proof restricts the map to the ordered tuples and applies that fact to the restriction.

## Remarks

- The bound is necessary for representing every continuous permutation-invariant function, not for representing every function: the mean, for instance, can be represented in a lower-dimensional space, and the source says so in its Section 4.1. Its Theorem 4.3 shows that a latent dimension equal to the number of elements is sufficient.
- The statement is about exact representation by continuous maps. It says nothing about what a network of that latent dimension learns, and the source warns that a large enough latent space is necessary but not sufficient for a trained model to reach the target (its Section 4.1).
- The theorem is stated for sets of real numbers. This page states it in that form and does not extend it to sets of vectors in $\mathbb{R}^d$.
