---
type: result
summary: On a diagonal quadratic with one coordinate of curvature a hundred times the others, gradient descent is limited to a step size of one over the largest curvature, while clipping or coordinate-wise scaling reaches the minimum in a few steps.
rigor: heuristic
provenance: published
source: "[[pan2023toward]]"
locator: "Section 1"
assumes: ["[[Quadratic model of training (definition)]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
models: ["[[Quadratic models of training]]"]
about: ["[[Adam versus SGD on transformers]]"]
review: draft
---

[[pan2023toward]] open with a diagonal quadratic that shows what coordinate-wise scaling buys. Let the training objective be a [[Quadratic model of training (definition)|quadratic model]] of the parameters,

$$f(\theta) = 100\,\theta_1^2 + \sum_{i>1} \theta_i^2 ,$$

whose gradient has first coordinate $200\,\theta_1$ and every other coordinate $2\,\theta_i$, and whose Hessian has spectral norm $200$. [[Gradient descent (definition)|Gradient descent]] with a step size above $1/100$ diverges along the first coordinate, and with a smaller one it moves slowly along the others; an update that scales each coordinate by its own gradient — adaptive algorithms, [[Sign descent (definition)|signSGD]], or clipping the first coordinate — can use a much larger learning rate and converge in a few steps.

```quote
Consider minimizing the diagonal quadratic function $f:\mathbb{R}^{d}\to\mathbb{R}$ given by $f(x)=x^{\top}Ax$, where $A_{11}=100$ and $A_{ii}=1$ for all $i>1$. The gradient is given by $\nabla f(x)=(200x_{1},2x_{2},\dots,2x_{d})$ and the Hessian has spectral norm $200$. If we run gradient descent, then by standard convex optimization analysis, we can choose a learning rate at most $\frac{1}{100}$ for any initial point, which will result in slow convergence. However, if we run adaptive algorithms, signSGD, or simply clip the first coordinate, we can use a much larger learning rate and converge in a few steps.
```

## Derivation

The stability of gradient descent along each coordinate is exact on a quadratic: along an eigenvector of the Hessian with eigenvalue $a_i$ the coordinate evolves by the factor $1 - \eta a_i$, which stays inside the unit circle only when $\eta < 2/a_i$ (the wiki's own computation, as in [[Sharpness]]). With $a_1 = 200$ and $a_i = 2$ for $i > 1$, a step size above $1/100$ diverges along the first coordinate and a step size below it moves the other coordinates by a factor $1 - 2\eta$ that is close to $1$; the minimum is reached only after many steps, at a rate the source does not compute. A coordinate-wise update that scales the first coordinate down by its own size and the others up can take $\eta$ of order $1/2$ in every coordinate and converges in a few steps; the source states this without computing the constants.

> [!notation]
> - $a_i$ — the $i$-th eigenvalue of the Hessian of the quadratic, the curvature along the $i$-th coordinate; the source writes the diagonal entries of `A`.

## Remarks

- The source states the example as motivation, in Section 1, and does not prove a convergence claim for it; the note records what the source says and the wiki's own computation of the stability threshold.
- The example is about the curvature, not the noise: it is a deterministic objective, and it shows what coordinate-wise scaling buys when the curvature is uneven across coordinates.
- What plays the part of the first coordinate in a trained transformer is what the measurements on this topic are about; the source argues that a small fraction of the coordinates carries both large gradient and large curvature, and states the positive correlation between the two as a conjecture (its Section 4.2).
- The source writes the objective `f`, the parameters `x` and the matrix `A`; this note writes the objective $f$ of the wiki and the parameters $\theta$, and quotes the source's symbols as the source writes them.
