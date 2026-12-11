---
type: assumption
summary: The objective function is drawn uniformly from all functions from the finite search space to the finite set of cost values, so every function has the same probability.
axis: data
source: "[[alabert2014nfl]]"
locator: "Theorem 2.1"
about: ["[[No free lunch theorems]]"]
review: draft
---

The objective function $f$ is drawn uniformly from all functions from the finite search space $\mathcal{X}$ to the finite set of cost values $\mathcal{Y}$: every function $h \in \mathcal{Y}^{\mathcal{X}}$ has probability $|\mathcal{Y}|^{-|\mathcal{X}|}$ of being the target.

> [!notation]
> - $h$ — a candidate objective function from the search space $\mathcal{X}$ to the cost values $\mathcal{Y}$, one of the functions the uniform distribution ranges over.

```quote
Assume that $\cal X$ and $\cal Y$ are finite sets. Let $f\colon\Omega\rightarrow{\cal Y}^{\cal X}$ be
a random variable that chooses functions $f(\omega)\in{\cal Y}^{\cal X}$ with the uniform discrete
probability law. That means,
for every $h\in{\cal Y}^{\cal X}$,
$$P\{\omega\in\Omega:\ f(\omega)=h\}=|{\cal Y}|^{-|{\cal X}|}\ ,$$
where $|\cdot|$ denotes cardinality.
```

## Remarks

- The uniform distribution is one distribution over all functions for which the equality holds, and it is not the only one: [[igel2003recent]] shows that a non-uniform distribution admits a No Free Lunch result exactly when it is constant on each histogram class, a condition that a randomly chosen distribution fulfills with probability zero (Theorem 6.1, and the paragraph after its proof, lines 603-607).
- [[A set of functions closed under permutation is exactly the sets for which the equality holds]] shows that on a subset the equality holds exactly when the subset is closed under permutation and the distribution on it is uniform.
- The condition restricts the `data` part of the setup: it fixes the distribution over the objective functions that the algorithm searches over. A distribution that is not uniform on all functions does not meet it.