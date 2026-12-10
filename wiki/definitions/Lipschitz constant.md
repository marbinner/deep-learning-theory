---
type: definition
kind: quantity
summary: The smallest number by which the change of a function is bounded, per unit of distance between two inputs.
review: draft
---

The **Lipschitz constant** of a function $f$ from $\mathbb{R}^d$ to $\mathbb{R}$ is the smallest number for which

$$\lvert f(x) - f(x') \rvert \le \mathrm{Lip}(f) \, \lVert x - x' \rVert$$

for all $x, x' \in \mathbb{R}^d$. It measures the worst-case sensitivity of the function to a change of its input, and it is finite exactly when the function is Lipschitz.

> [!notation]
> - $\mathrm{Lip}(f)$ — the Lipschitz constant of $f$: the smallest number such that $\lvert f(x) - f(x') \rvert \le \mathrm{Lip}(f) \lVert x - x' \rVert$ for all $x$ and $x'$.

## Remarks

- For a differentiable function the Lipschitz constant is the supremum of the norm of the gradient, $\mathrm{Lip}(f) = \sup_x \lVert \nabla f(x) \rVert$, so a bound on the gradient is equivalent to a bound on the Lipschitz constant; what does not bound it is a bound on the average of the squared gradient.
- The Lipschitz constant is a worst-case quantity over the whole input space, not an average. A function can have a small expected squared gradient and a large Lipschitz constant.
- A network's Lipschitz constant is at most the product of the operator norms of its weight matrices when its activation is one-Lipschitz and has no bias, which is how the [[law of robustness]] relates the size of a network to its smoothness.
