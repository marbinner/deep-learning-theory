---
type: assumption
aliases: [Coordinate-wise smooth objective, Coordinate-wise Lipschitz gradient]
summary: The gradient of the training objective is Lipschitz with a separate constant for each coordinate, so that the quadratic upper bound on the objective is a sum of one term per coordinate.
axis: objective
implies: ["[[Lipschitz gradient of the training objective]]"]
source: "[[safaryan2021stochastic]]"
locator: "Section 5.1"
review: draft
---

The training objective $\mathcal{L}$ is smooth with a non-negative constant $\kappa_i$ for each coordinate $i$:

$$\mathcal{L}(y) \le \mathcal{L}(x) + \langle \nabla \mathcal{L}(x), y - x \rangle + \sum_{i=1}^{p} \frac{\kappa_i}{2} (y_i - x_i)^2 \qquad \text{for all } x, y \in \mathbb{R}^p .$$

The constants may differ across coordinates, and the condition is the one the convergence rates of sign descent are stated in: the step of a coordinate contributes to the quadratic term with its own constant. It implies [[Lipschitz gradient of the training objective]] with the largest of the constants, which is the standard smoothness condition.

```quote
We start our convergence theory with single node setting, where $f$ is smooth with some non-negative constants $(L_{i})_{i=1}^{d}$, i.e.,

$$f(y)\leq f(x)+\langle\nabla f(x),y-x\rangle+\sum_{i=1}^{d}\frac{L_{i}}{2}(y_{i}-x_{i})^{2}$$

for all $x,\,y\in\mathbb{R}^{d}$. Let $\bar{L}\coloneqq\frac{1}{d}\sum_{i=1}^{d}L_{i}$.
```

> [!notation]
> - $\kappa_i$ — the smoothness constant of coordinate $i$ of the training objective.
> - $\bar\kappa$ — the average of the coordinate-wise smoothness constants.

## Remarks

- The source writes the objective as `f`, the parameters as `x` and the dimension as $d$; this note writes $\mathcal{L}$, $x$ and $y$ for two parameter vectors, and $p$ parameters, as the [[Notation]] does.
- The condition is on the objective as a function of the parameters, not on the data or the network that produce it. It fixes how fast the gradient can change with the parameters, coordinate by coordinate.
- [[Lipschitz gradient of the training objective]] is the same condition with one constant for every coordinate, and [[bernstein2018signsgd]] recover it from their coordinate-wise smoothness by taking the largest constant (Section 3). A result that assumes the coordinate-wise form may use the average $\bar\kappa$, which is smaller than the largest constant when the coordinates differ.
