---
type: assumption
summary: The two halves of the parameters of a diagonal linear network start at the same positive scale, α times the all-ones vector.
axis: initialization
source: "[[woodworth2020kernel]]"
locator: "Section 4, Theorem 1"
review: draft
---

The diagonal linear network starts at $w_+(0) = w_-(0) = \alpha \mathbf{1}$ with $\alpha > 0$: both halves of the parameters begin at the same scale $\alpha$, the vector $\mathbf{1}$ of all coordinates equal to one, so the model starts at zero output.

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.
> - $D$ — the depth of the model: the power to which each weight is raised.
> - $Q_\alpha$ — the regularizer that the gradient flow limit minimizes, at depth $D$ and scale $\alpha$.

```quote
We are particularly interested in the scale of initialization and capture it through a scalar parameter $\alpha\in\mathbb{R}_{+}$. [...] with the initial condition $\mathbf{w}_{\alpha,\mathbf{w}_{0}}(0)=\alpha\mathbf{w}_{0}$. [...] We will start by focusing on the special case where $\mathbf{w}_{0}=\mathbf{1}$.
```

## Remarks

- The source states a separate theorem for a general initialization `w_0` with no zero entries, whose regularizer is `Q_{α,w_0}` rather than `Q_α` (Section 4 of [[woodworth2020kernel]]), so the uniform initialization is a condition of the statements that name `Q_α`.
- The shape of the initialization does not change the small-scale limit: the source shows that for a general initialization with no zero entries the limit of `Q_α` is again proportional to the $\ell_1$ norm, while the large-scale limit depends on the shape (Section 5 of [[woodworth2020kernel]]).
- This is a condition on the initialization alone: the theorem that names it holds for any training inputs and labels that an exact fit reproduces.