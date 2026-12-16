---
type: definition
kind: quantity
summary: "The time derivative of the decision-boundary margin of one training example as the classifier parameters change during training."
source: "[[xu2023exploring]]"
locator: "Section 4.1, Definition 2"
review: draft
---

For a correctly classified training example $(x_i, y_i)$ at training time $t$, let $\rho_{\theta(t)}(x_i)$ be its [[Decision-boundary margin|decision-boundary margin]] under the parameters $\theta(t)$ evolving in continuous time. The **speed of the decision boundary** relative to example $i$ is the rate at which that margin changes:

$$s(x_i, t) = \frac{\mathrm{d}}{\mathrm{d}t} \rho_{\theta(t)}(x_i).$$

A positive speed means that the margin of the example grows, and a negative speed that the boundary moves closer to it.

```quote
To understand how the distance between the decision boundary $\Gamma_{y_{i}}(t)$ and $x_{i}$ changes, it suffices to focus on the curve of the closest boundary point $\hat{x}_{i}(t)$. We define the speed of the decision boundary to be the time derivative of the margin as follows:

[...]

Under the setting of definition 1, define the speed of the decision boundary w.r.t. $x_{i}$ as $s(x_{i},t)=\frac{d}{dt}R(x_{i},t)=\frac{d}{dt}\|\hat{x}_{i}(t)-x_{i}\|_{p}$.
```

> [!notation]
> - $s(x_i, t)$ — the speed of the decision boundary relative to training example $i$ at time $t$: the time derivative of the margin $\rho_{\theta(t)}(x_i)$.

## Remarks

- The source writes the margin as `R(x_{i},t)` and the derivative with an ordinary `d`; this note uses $\rho_{\theta(t)}(x_i)$ and the upright differential $\mathrm{d}$ of the wiki's notation.
- The source proves a closed form for the speed when the closest boundary point is locally defined and the logit margin is locally differentiable, in terms of the gradient of the logit margin at that point and the parameter update ([[xu2023exploring]], Proposition 3).
