---
type: definition
kind: property
summary: A set of objective functions that contains, for each of its functions, every function obtained from it by permuting the search space; a permutation of the search space only relabels the points, not the cost values.
source: "[[igel2003recent]]"
locator: "Section 2, Preliminaries"
about: ["[[No free lunch theorems]]"]
review: draft
---

Let $\mathcal{X}$ be a finite search space and $\mathcal{F}$ the set of all functions from $\mathcal{X}$ to a finite set of cost values $\mathcal{Y}$. A set $F \subseteq \mathcal{F}$ is **closed under permutation** if for every permutation $\pi$ of $\mathcal{X}$ and every function $f \in F$, the function $f \circ \pi$ is also in $F$: the set contains every relabeling of the points of its functions.

> [!notation]
> - $F$ — a subset of the set $\mathcal{F}$ of all objective functions, the set whose invariance under relabeling this definition names.

```quote
A set $F\subseteq\mathcal{F}$
is said to be c.u.p. if for any $\pi\in\Pi(\mathcal{X})$ and any function
$f\in F$ the function $f\circ\pi$ is also in $F$.
```

## Remarks

- A permutation of the search space relabels its points and leaves the cost values alone, so the functions in a set closed under permutation carry the same cost information under every relabeling of the search space.
- [[A set of functions closed under permutation is exactly the sets for which the equality holds]]: the equality of the performance distributions of all algorithms holds over a subset exactly when the subset is closed under permutation, with the distribution uniform on it.
- [[igel2003recent]] computes that the fraction of subsets closed under permutation among all subsets of $\mathcal{F}$ decreases with the sizes of the search and cost spaces and, for a cost set large enough relative to the search space, converges to zero double exponentially fast in the size of the search space (Theorem 4.1).