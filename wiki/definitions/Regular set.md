---
type: definition
kind: property
summary: "A set in Euclidean space whose intersection with almost every affine plane of codimension at most q has at most kappa components and whose intersection with almost every higher-codimension plane is empty."
source: "[[zhang2025covering]]"
locator: "Definition 2.1"
review: draft
---

Let $V \subseteq \mathbb{R}^N$, let $\kappa \ge 1$ and let $q$ be a non-negative integer. The set $V$ is **$(\kappa,q)$-regular** in $\mathbb{R}^N$ if:

1. for $\mu$-almost every affine plane $\Lambda$ of codimension $s \le q$ in $\mathbb{R}^N$, the intersection $V \cap \Lambda$ has at most $\kappa$ path-connected components;
2. for $\mu$-almost every affine plane $\Lambda$ of codimension $s \ge q+1$ in $\mathbb{R}^N$, the intersection $V \cap \Lambda$ is empty,

where $\mu$ is the measure on the affine Grassmannian invariant under rigid motions of $\mathbb{R}^N$.

```quote
#### Definition 2.1 .

We say a set $V\subseteq\R^{N}$ is a $(K,n)$ regular set in $\R^{N}$ if

- 1.

For $\mu$-almost all planes $L$ of codimension $n^{\prime}\leqslant n$ in $\R^{N}$, $V\cap L$ has at most $K$ path connected components.

- 2.

For $\mu$-almost all planes $L$ of codimension $n^{\prime}\geqslant n+1$ in $\R^{N}$, $V\cap L$ is empty.
```

> [!notation]
> - $V$ — the subset of $\mathbb{R}^N$ that is being tested for regularity.
> - $N$ — the dimension of the ambient Euclidean space.
> - $\kappa$ — the upper bound on the number of path-connected components of slices of $V$; the source writes it $K$.
> - $q$ — the dimension bound on the slices; for a real algebraic variety one may take $q$ equal to its intrinsic dimension. The source writes it $n$.
> - $s$ — the codimension of a test affine plane $\Lambda$.
> - $\Lambda$ — an affine plane in $\mathbb{R}^N$.
> - $\mu$ — the rigid-motion-invariant measure on the affine Grassmannian of planes in $\mathbb{R}^N$.

## Remarks

- The source notes that for a real algebraic variety $q$ can be taken as its intrinsic dimension (Section 2 after Definition 2.1), and that a $(\kappa,q)$-regular set is also $(\kappa',q')$-regular for any $\kappa'\ge \kappa$ and $q'\ge q$ (Remark 2.7).
- Bounded algebraic varieties, images of polynomial maps and more general semialgebraic sets are regular sets to which the covering bound applies (Section 2.3 and Section 4 of the source); [[Covering number of a regular set grows with its dimension and complexity]] states the resulting covering bound.
- A discrete set of $\kappa$ points is $(\kappa,0)$-regular, and a smooth $q$-dimensional variety is regular with $q$ its dimension; this is why the covering bound depends on dimension rather than ambient dimension alone.
