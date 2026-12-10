---
type: result
summary: A matrix of rank r is the sum of r rank-one matrices, each the outer product of a pair of its singular vectors weighted by the singular value.
rigor: proved
kind: proposition
provenance: published
source: "[[martin2012extraordinary]]"
locator: "Eq. (2)"
about: ["[[Singular value decomposition]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Singular value decomposition (definition)]]"]
review: draft
---

Let $A \in \mathbb{R}^{n \times p}$ have the [[singular value decomposition (definition)|singular value decomposition]] $A = U D V^\top$ of rank $r$, with positive singular values $s_1 \ge \dots \ge s_r > 0$ and columns $u_i$ of $U$ and $v_i$ of $V$. Then $A$ is the sum of $r$ rank-one matrices,

$$A = \sum_{i=1}^{r} s_i u_i v_i^\top .$$

Each term $s_i u_i v_i^\top$ is the outer product of the pair of singular vectors $u_i$ and $v_i$ scaled by the singular value $s_i$, and the terms are ordered by the size of that scale.

```quote
Equation (1) can also be written as a sum of rank-1 matrices, $$A=\sum_{i=1}^{r}\sigma_{i}u_{i}v_{i}^{T}\,,$$ where $\sigma_{i}$ is the $i$th singular value, and $u_{i}$ and $v_{i}$ are the $i$th columns of $U$ and $V$.
```

## Proof

The source gives the expansion as equation (2), directly after the definition of the decomposition: multiplying out $U D V^\top$ column by column gives $\sum_i s_i u_i v_i^\top$, and the terms with a zero singular value vanish, which leaves $r$ of them.

## Remarks

- The source writes the singular values as `\sigma_i`; this wiki writes $s_i$.
- The expansion is what makes the decomposition useful for approximation: keeping the first $k$ terms gives a matrix of rank $k$, and [[The best rank-k approximation of a matrix is its truncated singular value decomposition]] says that no matrix of rank $k$ is closer to $A$.
