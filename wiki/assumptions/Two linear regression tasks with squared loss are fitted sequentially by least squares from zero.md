---
type: assumption
summary: Starting from zero, the two tasks' squared losses are minimized one after the other to convergence, giving the least-squares projection for each task.
axis: algorithm
source: "[[goldfarb2024joint]]"
locator: "Scheme 1, Eqs. (3)–(4)"
review: draft
---

The model is a linear weight vector in input dimension $d$ initialized at zero. It is first trained by gradient descent on the squared error of task 1 to convergence, reaching the least-squares projection $X_1^+ y$. It is then trained from that vector on the squared error of task 2 to convergence, reaching

$$w_2=X_2^+y+\bigl(I_d-X_2^+X_2\bigr)w_1,$$

where $X_1^+$ and $X_2^+$ are the pseudoinverses. There is no replay and no constraint protecting the first task while the second is learned.

```quote
Scheme 1 Continual learning of two tasks

Initialize
$\mathbf{w}_{0}=\mathbf{0}_{p}$

Start from $\mathbf{w}_{0}$ and obtain $\mathbf{w}_{1}$ by minimizing
$\mathcal{L}_{1}(\mathbf{w})\!\triangleq\!\left\|{\mathbf{X}_{1}\mathbf{w}\!-\!\mathbf{y}}\right\|^{2}$ with (S)GD (to convergence)

Start from $\mathbf{w}_{1}$ and obtain $\mathbf{w}_{2}$ by minimizing
$\mathcal{L}_{2}(\mathbf{w})\!\triangleq\!\left\|{\mathbf{X}_{2}\mathbf{w}\!-\!\mathbf{y}}\right\|^{2}$ with (S)GD (to convergence)

Output $\mathbf{w}_{2}$
```

> [!notation]
> - $w_0,w_1,w_2$ — the weight vectors before training, after task 1, and after task 2; the source writes them `\mathbf{w}_0,\mathbf{w}_1,\mathbf{w}_2`.
> - $X_1^+,X_2^+$ — the pseudoinverses of the two task data matrices.

## Remarks

- The source notes that in the realizable case gradient descent on squared loss converges to the projection of the initialization onto the solution space, regardless of batch size for a small enough learning rate; the two steps are given by Eqs. (3)–(4).
- The algorithm has no access to stored examples from task 1 after it moves to task 2, and no memory budget is part of the model.
