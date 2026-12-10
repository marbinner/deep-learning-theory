---
type: definition
kind: property
summary: A region of parameter space in which the loss stays low, connected within the region, and with no global minimum in it.
source: "[[venturi2019spurious]]"
locator: "Definition 1"
review: draft
---

A **spurious valley** of the training objective $\mathcal{L}(\theta)$ is a path-connected component of a sublevel set $\{ \theta : \mathcal{L}(\theta) \le c \}$ that contains no global minimum of $\mathcal{L}$. A sublevel set is the region of parameter space where the loss is at most $c$; a component of it is a piece that cannot be joined to another piece by a path that stays inside the set. A valley is spurious when no global minimizer lies in it: a path that leaves the valley must first climb above the level $c$.

> [!notation]
> - $c$ — the level of the loss that fixes the sublevel set.

```quote
For all $c\in\mathbb{R}$ we define the sub-level set of $L$ as $\Omega_{L}(c)=\{{\boldsymbol{\theta}}\in\Theta\st L({\boldsymbol{\theta}})\leq c\}$. We define a spurious valley as a path-connected component of a sub-level set $\Omega_{L}(c)$ which does not contain a global minimum of the loss $L({\boldsymbol{\theta}})$.
```

## Remarks

- The source writes the loss as `L` and the parameter as `θ`; this note writes them $\mathcal{L}(\theta)$ and $\theta$, the wiki's symbols, and writes the sublevel set without a name for it.
- A spurious valley is a stronger obstruction than a single spurious local minimum. Every local minimum that is not global lies in one, but a valley says more: every path from inside it to a global minimum pays a climb above the level $c$, and the valley can have positive Lebesgue measure, so a random initialization can fall in it with positive probability.
- The definition says nothing about how hard it is to reach the valley: it is a statement about the landscape, not about the algorithm.
- Absence of spurious valleys is what [[venturi2019spurious]] prove for wide enough two-layer networks with activations of finite intrinsic dimension, and presence is what they construct for every width when the intrinsic dimension is infinite; see [[The two-layer network with finite intrinsic dimension has no spurious valleys]] and [[The two-layer network with infinite intrinsic dimension has arbitrarily bad spurious valleys]].