---
type: assumption
summary: Training starts with every trainable parameter equal to zero.
axis: initialization
source: "[[hastie2022surprises]]"
locator: "Proposition 1"
review: draft
---

Training starts from $\theta_0 = 0$: every trainable parameter is zero before the first step.

```quote
Initialize $\beta^{(0)}=0$, and consider running gradient descent on the least squares loss
```

## Remarks

- For linear regression, every iterate of gradient descent from zero is a linear combination of the training inputs: it lies in the row space of $X$. This is what selects the solution of minimum norm in [[Gradient descent from zero converges to the minimum-norm least squares solution]].
- The source writes the parameters at step $k$ as `\beta^{(k)}`.
