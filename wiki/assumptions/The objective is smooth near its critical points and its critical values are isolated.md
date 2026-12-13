---
type: assumption
summary: The training objective is twice continuously differentiable near its critical points, its critical points are isolated with a Hessian kernel of at most one dimension, and its value grows without bound as the parameters grow.
axis: objective
source: "[[wang2026residence]]"
locator: "Section 3.2, Assumption 4 (iii)–(iv)"
review: draft
---

The training objective $\mathcal{L}$ on $\mathbb{R}^d$ satisfies four long-time conditions: it is [[The objective is coercive|coercive]]; it is twice continuously differentiable near its critical set, with the second-moment map of the optimizer once continuously differentiable there; its critical points are isolated; and the kernel of the Hessian at every critical point has dimension at most one.

```quote
#### Assumption 4 (Long-time conditions) .

[...]

- (iii)

Local smoothness. $F\in C^{2}$ and $S\in C^{1}$ near
$\operatorname{Crit}(F)$;

- (iv)

Hessian nullity at most one. The critical points
are isolated, and $\dim\ker\nabla^{2}F(q)\leq 1$ for every
$q\in\operatorname{Crit}(F)$;
```

> [!notation]
> - $\operatorname{Crit}(\mathcal{L})$ — the critical set: the parameters at which the gradient of the objective vanishes; the source writes it `\operatorname{Crit}(F)` for its objective `F`.
> - $a$ — the limit of the memory rate of the first-moment estimate of [[AdamW]]; the source's relation between the two memory rates, its part (ii), compares it with the limit `b` of the second.

## Remarks

- The source states the four conditions as parts (i) and (iii)–(iv) of its Assumption 4, alongside part (ii), a relation between the two memory rates of AdamW that belongs to the algorithm, and part (v), nondegeneracy — a Hessian with nonzero determinant at every critical point — which this note leaves out: part (v) is used only in the source's Theorem 2(c), and the source says that part (v) strengthens part (iv) and that both allow saddle points. Part (i), coercivity, has a note of its own, [[The objective is coercive]], and this note keeps the three local conditions.
- Isolated critical points with a Hessian kernel of at most one dimension rule out flat critical manifolds and degenerate saddles with a kernel of dimension two or more; in high dimension this is a strong condition, which is why the source's global results are about scalar or effectively one-dimensional escape rather than about trained networks.
- The condition restricts the objective as a function of the parameters, not the optimizer; the memory-rate condition (ii) is stated in [[AdamW is run with a fixed small step size and an independent draw at every step]].