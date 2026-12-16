---
type: assumption
summary: The first task's labels are exactly fitted by some linear weight vector; the rotated second task is therefore realizable by the transformed weights.
axis: target
source: "[[goldfarb2024joint]]"
locator: "Assumption 1"
review: draft
---

There is a weight vector $w^\star$ such that $X_1 w^\star$ equals the label vector. Because $X_2=X_1Z$, the transformed vector $Z^\top w^\star$ fits the second task as well. In the source's notation the orthogonal map is $O$ and the input dimension is $p$.

```quote
#### Assumption 1 (Realizability) .

There exists a solution $\mathbf{w}^{\star}\in\mathbb{R}^{p}$ such that
$\mathbf{X}_{1}\mathbf{w}^{\star}=\mathbf{X}\mathbf{w}^{\star}=\mathbf{y}$.

Note that this assumption implies that the second task is also realizable (since ${\mathbf{X}_{2}(\mathbf{O}^{\top}\mathbf{w}^{\star})=\mathbf{X}\mathbf{O}\mathbf{O}^{\top}\mathbf{w}^{\star}=\mathbf{X}\mathbf{w}^{\star}=\mathbf{y}}$).
```

> [!notation]
> - $w^\star$ — a weight vector fitting the first task; the source writes it `\mathbf{w}^\star`.
> - $X_1$ — the first task's data matrix.
> - $Z$ — the random orthogonal transformation of the second task; the source writes it `\mathbf{O}`.

## Remarks

- The source notes that when the input dimension is at least twice the rank of $X_1$, the two tasks are also jointly realizable with high probability, but the result only needs the existence of a separate minimizer for each task.
- The assumption is on the target, not on the input distribution: the first data matrix can be arbitrary.
