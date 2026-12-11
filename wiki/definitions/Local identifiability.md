---
type: definition
kind: property
summary: "The reference dictionary is a local minimum of the learning objective: it can be told apart from every other dictionary in a neighbourhood, though not from its sign flips and permutations, which no objective of this kind can distinguish."
source: "[[wu2016local]]"
locator: "Definition 2.1"
review: draft
---

Let $\Phi(\mathbf{D})$ be an objective for learning a dictionary from data, minimized over dictionaries $\mathbf{D}$ in a constraint set. The reference dictionary $\mathbf{D}^{o}$ that generated the signals is **locally identifiable** with respect to $\Phi$ when it is a local minimum of $\Phi$: some neighbourhood of $\mathbf{D}^{o}$ contains no dictionary with a smaller objective value.

```quote
Definition 2.1 . (Local identifiability) Let $L({\mathbf{D}}):{\mathcal{D}}\to\mathbb{R}$ be an objective function. We say that the reference dictionary ${\mathbf{D}}_{0}$ is locally identifiable with respect to $L({\mathbf{D}})$ if ${\mathbf{D}}_{0}$ is a local minimum of $L({\mathbf{D}})$.
```

> [!notation]
> - $\mathbf{D}$ — a dictionary: a matrix whose columns are the atoms.
> - $\Phi(\mathbf{D})$ — the objective whose local minimum at $\mathbf{D}^{o}$ the definition refers to; the source writes it `L(D)`.

## Remarks

- The objective of sparse coding is invariant to sign flips and permutations of the atoms, so $\mathbf{D}^{o}$ and every dictionary obtained from it by flipping column signs or permuting columns have the same value; local identifiability can hold only for the whole equivalence class.
- Being locally identifiable says nothing about finding the local minimum: it is a property of the objective and the data model, not of an algorithm.
- [[gribonval2015sparse]] apply the same notion to the $\ell_1$-penalized least-squares objective and to the whole equivalence class of $\mathbf{D}^{o}$, showing a local minimum within a controlled Frobenius distance of $\mathbf{D}^{o}$; in the noiseless case the reference dictionary itself is an exact local minimum of the $\ell_1$-exact-recovery objective (their Section III-A 2), and for an orthonormal dictionary of the penalized objective as well (their Section III-B 1). [[wu2016local]] state the definition for the $\ell_1$-minimization objective of their equations (1)-(2).