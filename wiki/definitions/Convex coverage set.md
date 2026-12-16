---
type: definition
kind: object
summary: "The set of successor-feature vectors of policies that are optimal for at least one weight vector of a linear reward family."
source: "[[alegre2025constructing]]"
locator: "Section 3, Equation (6)"
uses: ["[[Successor features]]"]
review: draft
---

Let $\mathcal{W}$ be a set of task weight vectors and let $\psi^g$ denote the [[Successor features]] of a policy $g$. A **convex coverage set** is the set of successor-feature vectors

$$\mathrm{CCS}=\{\psi^g\mid \exists\zeta\in\mathcal{W}\text{ such that }\psi^g\cdot\zeta\geq\psi^{g'}\cdot\zeta\text{ for every policy }g'\}.$$

The source takes the minimal such set, which is unique.

```quote
Existing algorithms capable of optimally solving all tasks in $\mathcal{M}_{\text{lin}}^{\bm{\mathbf{\phi}}}$ often identify a set of policies, $\Pi_{k}=\{\pi_{i}\}_{i=1}^{n}$, such that their associated SF vectors, $\Psi=\{\bm{\mathbf{\psi}}^{\pi_{i}}\}_{i=1}^{n}$, form a convex coverage set (CCS) (Alegre et al., 2022). A CCS is a set of SF vectors that allows the optimal value function, $v^{*}_{\bm{\mathbf{w}}}=\bm{\mathbf{\psi}}^{\pi^{*}_{\bm{\mathbf{w}}}}\cdot\bm{\mathbf{w}}$, for any given task $\bm{\mathbf{w}}\in\mathcal{W}$, to be directly identified:

$\displaystyle\mathrm{CCS}$
$\displaystyle\triangleq\{\bm{\mathbf{\psi}}^{\pi}\ |\ \exists\bm{\mathbf{w}}\in\mathcal{W}\ \text{s.t.}\ \forall\pi^{\prime},\bm{\mathbf{\psi}}^{\pi}\cdot\bm{\mathbf{w}}\geq\bm{\mathbf{\psi}}^{\pi^{\prime}}\cdot\bm{\mathbf{w}}\}.$
```

> [!notation]
> - $\mathcal{W}$ — the set of task weight vectors over which tasks range.
> - $\mathrm{CCS}$ — the convex coverage set of successor-feature vectors.

## Remarks

- The source writes the task weight as `\bm{\mathbf{w}}` and takes $\mathcal{W}$ to be the simplex of convex combinations of features, noting that linear rewards reduce to this case by Appendix B. This note writes the weight as $\zeta$. The size of a convex coverage set can grow exponentially with the number of features, which motivates smaller behavior bases.
