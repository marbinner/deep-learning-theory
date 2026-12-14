---
type: result
summary: An embedding matrix that uses all available capacity is, up to a rotation and a permutation of features, block diagonal with blocks proportional to matrices whose rows are orthonormal.
rigor: proved
kind: theorem
provenance: published
source: "[[scherlis2022polysemanticity]]"
locator: "Theorem 2 and Appendix H"
uses: ["[[Feature capacity]]"]
about: ["[[Superposition]]"]
review: draft
---

Call an embedding matrix $E \in \mathbb{R}^{m \times N}$ *efficient* when its [[Feature capacity|capacities]] saturate the bound, $\sum_{i=1}^{N} C_i = m$. Every efficient matrix can be written as

$$E = QGP,$$

where $Q$ is an $m \times m$ orthogonal matrix, $P$ is an $N \times N$ permutation matrix, and $G$ is block diagonal with blocks that are positive scalar multiples of matrices whose rows are orthonormal. Conversely, every matrix of this form is efficient.

```quote
In other words: a sufficient condition for efficiency is that $W$ is a $D\times N$ matrix of the form $QBP$, where

$Q$ is a $D\times D$ orthogonal matrix, [...] $P$ is an $N\times N$ permutation matrix, and [...] $B$ is a $D\times N$ block-diagonal matrix whose (rectangular) blocks are of the form $R_{k}\sqrt{\gamma_{k}}$, where $\gamma_{k}$ is a positive scalar and $R_{k}$ is a semiorthogonal matrix.
[...]
#### Theorem 2

This is also a necessary condition; all efficient matrices are of this form.
```

> [!notation]
> - $Q$ — an orthogonal matrix that rotates the embedding space.
> - $P$ — a permutation matrix that reorders the features.
> - $G$ — a block-diagonal matrix whose blocks are positive scalar multiples of matrices with orthonormal rows.

## Proof

In the source, Theorem 2 and Appendix H. The appendix shows that equality in the capacity bound forces the embedding vectors to split into orthogonal blocks; within each block all vectors are scaled by a common positive factor and their directions are those of a matrix with orthonormal rows. It also proves that every capacity allocation summing to $m$ is realized by such a block-semi-orthogonal matrix, which is Theorem 1 of the paper.

## Remarks

The blocks are the paper's tegum factors. Features in different blocks are orthogonal and do not interfere; features in the same block share a subspace and do interfere. The paper calls a matrix whose rows are orthonormal *semiorthogonal*.
