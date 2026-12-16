---
type: assumption
summary: The training objective has a constant L2 penalty on all parameters except biases and embedding parameters.
axis: objective
source: "[[sukenik2025neural]]"
locator: "Equation (7) and Theorem 4.3"
review: draft
---

The training objective adds an [[L2 regularization (definition)|L2 penalty]] of strength $\lambda>0$ on the subset $\theta_{\mathrm{pen}}$ of parameters that excludes all biases and the embedding parameters, and $\lambda$ is independent of the number of layers:

$$\mathcal{L}(f_\theta(X),Y) + \frac{\lambda}{2}\lVert\theta_{\mathrm{pen}}\rVert^2 .$$

```quote
We consider the following optimization problem: [...] where $\lambda>0$, $\bar{\theta}$ is the subset of parameters that excludes biases and the parameters in embedding layers ($W_{e},W_{p},W_{0}$), and $\mathcal{L}$ is a continuous, non-negative loss. [...] Consider the optimization problem (7) with $\lambda$ independent of the number of layers.
```

> [!notation]
> - $\theta_{\mathrm{pen}}$ — the subset of parameters that excludes biases and embedding parameters.
> - $Y$ — the matrix of one-hot class labels, with one column per training example.

## Remarks

- The source writes the penalized parameter subset as `\bar{\theta}`; this note writes $\theta_{\mathrm{pen}}$.
- This is the regularization used in Theorem 4.3 of [[sukenik2025neural]], whose conclusion is the approximate collapse of global optima in Corollary 4.5.
