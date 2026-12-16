---
type: assumption
summary: Most of the input distribution lies in disjoint small balls around the training inputs with balanced mass.
axis: data
source: "[[miyagawa2026symmetry]]"
locator: "Section 5, Equation 13"
review: draft
---

Let $\varepsilon > 0$, $\delta \in [0, 1)$, and $\nu \ge 1$, and suppose there are measurable sets $V_1, \dots, V_n$ such that for every training input $x_i$ the set $V_i$ lies in the Euclidean ball of radius $\varepsilon$ around $x_i$, the sets $V_i$ are pairwise disjoint, their union has probability at least $1-\delta$ under the input distribution, and each has probability at most $\nu/n$.

> [!notation]
> - $\varepsilon$ — the radius of the balls around the training inputs.
> - $\delta$ — the upper bound on the mass of the input distribution outside the union of the balls.
> - $\nu$ — the factor by which the mass of a single ball may exceed $1/n$.
> - $V_i$ — the measurable set associated with the $i$-th training input.

```quote
Under a balanced local covering condition, most test mass lies near the training samples.
[...]
Let $\varepsilon>0$, $\delta\in[0,1)$, and $\nu\geq 1$. We assume that there exist measurable sets $V_{1},\dots,V_{n}$ such that

$\displaystyle V_{i}\subset B(x_{i},\varepsilon)\ \ \text{for all }i,\qquad V_{i}\cap V_{j}=\varnothing\ \ \text{for }i\neq j,$

$\displaystyle\mathbb{P}_{X}\Bigl(\bigcup_{i=1}^{n}V_{i}\Bigr)\geq 1-\delta,\qquad \mathbb{P}_{X}(V_{i})\leq\frac{\nu}{n}\ \ \text{for all }i,$

(13)

where for $x\in\mathcal{X}\subset\mathbb{R}^{d}$ and $\varepsilon>0$,
$B(x,\varepsilon):=\{y\in\mathcal{X}:\|y-x\|_{2}<\varepsilon\}$
denotes the Euclidean ball in the input space.
We refer to the covering hypothesis above as the $(\varepsilon,\delta,\nu)$-balanced local covering condition.
```
