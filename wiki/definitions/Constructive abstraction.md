---
type: definition
kind: property
summary: A high-level causal model is a constructive abstraction of a low-level one when a partition of the low-level variables into one cell per high-level variable gives a translation under which the two models agree on every intervention.
source: "[[beckers2019abstracting]]"
locator: "Definition 3.19"
review: draft
---

A **constructive abstraction** is a high-level causal model that is a faithful simplification of a low-level causal model, with each variable of the high-level model computed from a cluster of variables of the low-level one. The variables of the low-level model are partitioned into one non-empty cell $P_Y$ for each variable $Y$ of the high-level model, and possibly one further cell of variables that are dropped. For each $Y$ a map $\tau_Y$ sends a setting of $P_Y$ to a value of $Y$, and the maps together give a map $\tau$ from settings of the low-level model to settings of the high-level one. The relation holds when $\tau$ is surjective, there is a surjective map from the low-level exogenous settings to the high-level ones that is compatible with $\tau$, every intervention on the high-level model is the image under $\tau$ of an intervention on the low-level one, and for every low-level intervention for which that image is defined, the result of intervening on the low-level model and then applying $\tau$ is the result of applying the image intervention to the high-level model.

```quote
$M_{H}$ is a constructive $\tau$-abstraction of $M_{L}$ if $M_{H}$ is a strong $\tau$-abstraction of $M_{L}$ and, if ${\cal V}_{H}=\{Y_{1},\ldots,Y_{n}\}$, then there exists a partition $P=\{\vec{Z}_{1},\ldots,\vec{Z}_{n+1}\}$ of ${\cal V}_{L}$, where $\vec{Z}_{1},\ldots,\vec{Z}_{n}$ are nonempty, and mappings $\tau_{i}:{\cal R}_{L}(\vec{Z}_{i})\rightarrow{\cal R}_{H}(Y_{i})$ for $i=1,\ldots,n$ such that $\tau=(\tau_{1},\ldots,\tau_{n})$; that is, $\tau(\vec{v}_{L})=\tau_{1}(\vec{z}_{1})\cdot\ldots\cdot\tau_{n}(\vec{z}_{n})$, where $\vec{z}_{i}$ is the projection of $\vec{v}_{L}$ onto the variables in $\vec{Z}_{i}$, and $\cdot$ is the concatenation operator on sequences. $M_{H}$ is a constructive abstraction of $M_{L}$ if it is a constructive $\tau$-abstraction of $M_{L}$ for some $\tau$.
```

> [!notation]
> - $Y$ — a variable of the high-level model.
> - $P_Y$ — the cell of low-level variables that the high-level variable $Y$ is computed from.
> - $\tau$ — the translation from settings of the low-level model to settings of the high-level one.

## Remarks

- The source states the definition for deterministic causal models with exogenous variables and writes the low-level and high-level models as `M_L` and `M_H`; this note names them in words.
- The condition that the high-level model is a *strong* $\tau$-abstraction is what makes every high-level intervention correspond to a low-level one; the source's Definition 3.15 states it, and Definition 3.13 states the $\tau$-abstraction that it strengthens.
- The source conjectures, without proof, that every strong $\tau$-abstraction is constructive up to technical conditions (Section 3.4). The definition here does not depend on that conjecture.
