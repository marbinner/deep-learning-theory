---
type: assumption
summary: The activation is differentiable and the absolute value of its derivative is bounded by a fixed number.
axis: architecture
source: "[[pascanu2013difficulty]]"
locator: "Section 2.1"
review: draft
---

The activation $\varphi$ is differentiable, and there is a number $\gamma$ such that

$$|\varphi'(z)| \le \gamma \qquad \text{for every } z \in \mathbb{R}.$$

The bound is what the gradient of a recurrent network inherits at every step: the Jacobian of one step is a diagonal matrix of activation derivatives times the recurrent weight matrix, and its norm is at most $\gamma$ times the norm of that matrix. For the hyperbolic tangent $\gamma = 1$, and for the logistic sigmoid $\gamma = 1/4$.

> [!notation]
> - $\gamma$ — the bound on the absolute derivative of the activation.
> - $z$ — an input to the activation.

```quote
We can generalize these results for nonlinear functions $\sigma$ where the absolute values of $\sigma^{\prime}(x)$ is bounded (say by a value $\gamma\in\mathcal{R}$) and therefore $\left\|diag(\sigma^{\prime}(\mathbf{x}_{k}))\right\|\leq\gamma$.
```

## Remarks

- The source writes the activation as `σ` and its bound as `γ`; this note writes the activation as $\varphi$, as the [[Notation]] does, and keeps the source's letter for the bound.
- The bound is on the derivative wherever it exists. For the ReLU activation the derivative is $0$ or $1$, so $\gamma = 1$ where the derivative is defined.
