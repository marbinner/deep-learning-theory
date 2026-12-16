---
type: assumption
summary: "Training minimizes the logistic cross-entropy loss of a binary classification task plus an L2 penalty on the parameters with coefficient lambda."
axis: objective
source: "[[pezeshki2021gradient]]"
locator: "Section 3.2, Eq. (5)"
review: draft
---

The objective is the binary cross-entropy loss on the label-signed logits plus an $\ell_2$ penalty:

$$\mathcal{L}(\theta)=\mathbf{1}\cdot\log\bigl[1+\exp(-Y\hat y)\bigr]+\frac{\lambda}{2}\lVert\theta\rVert^2,$$

where $Y$ is the diagonal matrix of labels and $\lambda\ge 0$ is the weight decay coefficient.

```quote
We consider the widely used ridge-regularized cross-entropy loss function,
[...]
where $\mathbf{1}$ is a vector of size $n$ with all its elements equal to 1. This vector form simply represents a summation over all the elements of the vector it is multiplied to. $\lambda\in[0,\infty)$ denotes the weight decay coefficient.
```

> [!notation]
> - $Y$ — the diagonal matrix of labels $y_i\in\{-1,1\}$.
> - $\hat y$ — the vector of network logits.

## Remarks

The source introduces this loss as the widely used ridge-regularized cross-entropy objective. The theorem compares the responses at the optimum of this loss when the feature strengths change; the optimization trajectory itself is treated separately.
