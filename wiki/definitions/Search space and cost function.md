---
type: definition
kind: object
summary: A finite set of candidate solutions and the function that assigns to each of them a cost value; the target the algorithms in a No Free Lunch theorem search over.
source: "[[igel2003recent]]"
locator: "Section 2, Preliminaries"
about: ["[[No free lunch theorems]]"]
review: draft
---

A **search space** is a finite set $\mathcal{X}$ of candidate solutions, and a **cost function** is a function $f$ from $\mathcal{X}$ to a finite set $\mathcal{Y}$ of cost values. The cost function is the objective to be optimized, and it is the target of the search: the algorithm that searches learns about it only through the cost values of the points it evaluates.

```quote
A finite search space $\mathcal{X}$ and a finite set of cost-values $\mathcal{Y}$ are
presumed. Let $\mathcal{F}$ be the set of all objective functions $f:\mathcal{X}\to\mathcal{Y}$
to be optimized (also called target, fitness, energy, or cost functions).
```

## Remarks

- Both sets are finite. This is the setting of [[igel2003recent]]; [[alabert2014nfl]] asks what survives when $\mathcal{X}$ is the continuum $[0,1]$ and $\mathcal{Y}$ the real line.
- The definition fixes the `data` part of the setup of a search problem: it says what the algorithm is searching over, before any distribution over functions is placed on it. The uniform distribution over all functions is [[Uniform distribution over all functions of a finite search space]].