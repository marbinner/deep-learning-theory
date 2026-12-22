---
type: assumption
summary: "Every step takes one fresh example, moves the weight matrix along the gradient on the matrices with orthonormal columns and projects it back, and at the end a square matrix is fitted by least squares on further fresh examples."
axis: algorithm
source: "[[benarous2025learning]]"
locator: "Algorithm 1 and Eq. (4.1), Section 4"
review: draft
---

Let $W \in \mathbb{R}^{d \times m}$ be the matrix whose columns are the weight vectors.

- **Learning the directions.** Every step draws one fresh example. It subtracts $\eta$ times the gradient of the loss along the matrices with orthonormal columns, and then multiplies the result $\tilde W$ by $(\tilde W^\top \tilde W)^{-1/2}$, which makes the columns orthonormal again.
- **Final fit.** After the last step, the weights become $W A$ for the matrix $A \in \mathbb{R}^{m \times m}$ that has the smallest squared loss on another set of fresh examples, of the order of $m^2 \log^5 d$.

```quote
To this end, we use online SGD on Stiefel manifold [6] with polar retraction. [...] After the feature learning phase, we perform a fine-tuning step to rotate $\bm{W}_{t}$ so that each $\bm{w}_{j}$ aligns with the corresponding teacher direction $\bm{\theta}_{j}$.
```

> [!notation]
> - $\tilde W$ — the weight matrix after the gradient step and before the columns are made orthonormal again.
> - $A$ — the matrix of the final fit.

## Remarks

- This is not plain SGD. The steps keep the weight vectors at unit length and orthogonal to each other, so they learn the space that the teacher spans. The final fit sets the lengths, which the steps cannot learn.
- With a width of one the steps are those of [[Spherical online SGD]] up to details of the projection.
- A risk that is said to hold at a given step is the risk of the network that the final fit would give from there.
