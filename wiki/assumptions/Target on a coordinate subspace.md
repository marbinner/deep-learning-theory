---
type: assumption
summary: The target depends on the input only through a subset of its coordinates, not through a general subspace.
axis: target
source: "[[abbe2023leap]]"
locator: "Section 3"
review: draft
---

The target function $f^\star$ depends on the input only through $r$ of its coordinates: there is a function $g$ of $r$ variables and distinct indices $i_1, \dots, i_r \in \{1, \dots, d\}$ such that

$$f^\star(x) = g(x_{i_1}, \dots, x_{i_r})$$

for every $x \in \mathbb{R}^d$. The $r$ relevant directions are then $r$ standard basis vectors of $\mathbb{R}^d$, so the principal subspace of the target is a coordinate subspace, spanned by $e_{i_1}, \dots, e_{i_r}$, and not a general $r$-dimensional subspace.

```quote
For the purpose of our analysis, we assume that ${\bm{z}}$ is a subset of $P$ coordinates of ${\bm{x}}$ instead of a general subspace. This limitation of our analysis is because of an entrywise projection step that we perform during training for technical reasons, and which makes the training algorithm non-rotationally equivariant
```

> [!notation]
> - $r$ — the number of relevant directions of the target.
> - $g$ — the link function of the target, a function of the $r$ relevant directions.
> - $e_i$ — the $i$-th standard basis vector of $\mathbb{R}^d$.

## Remarks

- [[Low-degree polynomial target on a low-dimensional subspace]] allows the $r$ relevant directions to be any linearly independent vectors. This note is the special case in which they are input coordinates: the projection is a selection matrix, with one $1$ in each row and zeros elsewhere, so its rows are orthonormal.
- The source needs the special case because of an entrywise projection step in its algorithm, which is not rotationally equivariant; it says the restriction is a limitation of the analysis rather than of the learning problem.
