---
type: assumption
summary: "The loss on an example depends on the input through its projections on a fixed number of trained and fixed vectors, and its gradient in these projections is bounded and has five bounded derivatives."
axis: [architecture, objective]
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Closure of training on a small state]]", "[[Effective dynamics of summary statistics]]"]
implies: ["[[Smooth loss of a fixed number of input projections]]"]
review: draft
---

There are $q$ vectors in $\mathbb{R}^d$, some trained and the others fixed. They are the columns of a matrix $U\in\mathbb{R}^{d\times q}$. The loss on an example is a function of the projections $h=U^\top x$ alone, plus the penalty $\frac\lambda2$ times the squared lengths of the trained columns, with $\lambda\ge0$. Let $\gamma(h)\in\mathbb{R}^q$ be the gradient of this function in $h$, with the entries of the fixed columns replaced by zero. A part of the loss that depends on the projections on the fixed columns alone does not change the training, and we leave it out. The map $\gamma$ is five times continuously differentiable, and it and its derivatives up to order five are bounded by a number $\Lambda$.

> [!notation]
> - $q$ — the number of trained and fixed vectors together.
> - $U$ — the matrix whose columns are the trained and the fixed vectors.
> - $h$ — the projections of an input on these vectors.
> - $\gamma$ — the gradient of the loss on an example in the projections on the trained vectors.
> - $\Lambda$ — a bound on $\gamma$ and its first five derivatives.

## Remarks

- **An example.** A student with one hidden layer and fixed output weights learns a teacher of the same kind on half the squared error, and the activation is bounded with six bounded derivatives, such as the hyperbolic tangent. The columns of $U$ are the first-layer weights of the student and of the teacher.
- **What it excludes.** Trained output weights, the ReLU, and with the squared loss activations such as the softplus, whose product with its own derivative is unbounded.
- [[Smooth loss of a fixed number of input projections]] allows derivatives that grow like a polynomial and also trained scalars. It is weaker: without the part that only the fixed columns see, the loss is the integral of $\gamma$ along a straight line, and its derivatives grow at most linearly.
