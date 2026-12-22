---
type: definition
kind: object
summary: The problem of minimizing a chosen norm of the parameters of a homogeneous network subject to every training example having a margin of at least one, with its first-order conditions.
source: "[[gronich2026implicit]]"
locator: "Section 2.4, Problem (11) and Definition 2.1"
uses: ["[[Homogeneous network]]", "[[Maximum-margin problem for homogeneous networks]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$, trained on examples $(x_i, y_i)$ with $y_i \in \{-1, 1\}$, and let $q_i(\theta) = y_i \Phi(\theta; x_i)$ be the margin of example $i$. For a norm $\lVert \cdot \rVert$ on the parameters, the **maximum-margin problem in the norm** $\lVert \cdot \rVert$ is

$$\min_{\theta} \frac{1}{2} \lVert \theta \rVert^2 \quad \text{such that} \quad q_i(\theta) \ge 1 \text{ for every } i .$$

A feasible point $\theta$ satisfies its **Karush–Kuhn–Tucker conditions** if there are weights $a_1, \dots, a_n \ge 0$ and elements $v_i$ of the Clarke subdifferential of $\Phi(\,\cdot\,; x_i)$ at $\theta$ such that

$$\sum_{i=1}^n a_i y_i v_i \in \partial \Bigl( \tfrac{1}{2} \lVert \theta \rVert^2 \Bigr) \qquad \text{and} \qquad \sum_{i=1}^n a_i \bigl( q_i(\theta) - 1 \bigr) = 0 .$$

Only the examples with the smallest margin can have a positive weight.

> [!notation]
> - $a_i$ — the weight of example $i$ in the first-order conditions, its Lagrange multiplier.
> - $v_i$ — an element of the Clarke subdifferential of the output on example $i$ with respect to the parameters; the gradient where the output is differentiable.

```quote
Minimizing the norm $\left\lVert\bm{\theta}\right\rVert$ while preserving feasibility ($\forall i\in[m]:y_{i}f(\mathbf{x}_{i};\bm{\theta})\geq 1$) is known to be equivalent to maximizing the margin $\gamma(\bm{\theta})$. For general homogeneous models, Problem (11) is non-convex, and the implicit bias of algorithms towards minimizing it is shown in light of the KKT (Karush-Kuhn-Tucker) conditions, which are local stationarity conditions: [...] A point $\bm{\theta}\in\mathbb{R}^{p}$ with $y_{i}f(\mathbf{x}_{i};\bm{\theta})\geq 1$ for all $i\in[m]$ is said to satisfy the KKT conditions of Problem (11) if there exist
```

## Remarks

- The Euclidean norm gives the [[maximum-margin problem for homogeneous networks]].
- The norm decides what counts as a large margin. The problem is the same as making $\min_i q_i(\theta / \lVert \theta \rVert)$ as large as possible, so two norms can rank the same two networks differently.
- For a linear predictor, which is homogeneous of order one, the problem is convex and a Karush–Kuhn–Tucker point is a solution. For a deeper network the problem is not convex, and such a point need not be a solution, nor even a local one.
- The source writes the weights as `\lambda_i` and the subgradients as `\mathbf{h}_i`.
