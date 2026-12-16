---
type: assumption
summary: Each of the two tasks is fitted by minimizing the Euclidean squared error of its linear predictions.
axis: objective
source: "[[goldfarb2024joint]]"
locator: "Section 2.2, Scheme 1"
review: draft
---

For each task $i\in\{1,2\}$, the objective is the squared Euclidean error of a linear predictor with weight vector $w$ on the task's data matrix $X_i$ and labels. Forgetting is measured by the same task-1 squared loss after task 2 is learned.

```quote
We analyze the most natural continual learning scheme. That is,
given two tasks $\left({\mathbf{X}_{1},\mathbf{y}}\right),\left({\mathbf{X}_{2},\mathbf{y}}\right)$,
we learn them sequentially with a gradient algorithm, without explicitly trying to prevent forgetting.

Scheme 1 Continual learning of two tasks

Initialize
$\mathbf{w}_{0}=\mathbf{0}_{p}$

Start from $\mathbf{w}_{0}$ and obtain $\mathbf{w}_{1}$ by minimizing
$\mathcal{L}_{1}(\mathbf{w})\!\triangleq\!\left\|{\mathbf{X}_{1}\mathbf{w}\!-\!\mathbf{y}}\right\|^{2}$ with (S)GD (to convergence)

Start from $\mathbf{w}_{1}$ and obtain $\mathbf{w}_{2}$ by minimizing
$\mathcal{L}_{2}(\mathbf{w})\!\triangleq\!\left\|{\mathbf{X}_{2}\mathbf{w}\!-\!\mathbf{y}}\right\|^{2}$ with (S)GD (to convergence)
```

> [!notation]
> - $X_1,X_2$ — the data matrices of the two tasks.

## Remarks

- This is the source's training error, not an expected test risk over a data distribution; the paper notes that a generalization analysis would need an additional distributional assumption (Section 2.2, after Definition 2).
- The wiki also has a general [[Squared loss]] definition; this note records the specific two-task objective of the source.
