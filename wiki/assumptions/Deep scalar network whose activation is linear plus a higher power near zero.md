---
type: assumption
summary: "A deep bias-free network with one output whose activation has a bounded derivative and, near zero, is a positive multiple of its input plus a term of order two or more."
axis: architecture
source: "[[rawal2026theory]]"
locator: "Section 2"
implies: ["[[Deep bias-free network with a continuously differentiable activation]]"]
review: draft
---

The model is a [[Deep bias-free network with a continuously differentiable activation|deep bias-free network]] with one output and with hidden layers of one width. Its activation has a bounded derivative on the whole line, $\varphi(0) = 0$, and near zero

$$\varphi(u) = \varphi'(0)\, u + c_q u^q + O(u^{q+1}) , \qquad \varphi'(0) > 0, \quad c_q \ne 0, \quad q \ge 2 ,$$

with $q + 1$ continuous derivatives in a neighbourhood of zero.

```quote
We take the activation $\sigma:\mathbb{R}\to\mathbb{R}$ as globally $C^{1}$ with bounded derivative, $C^{q+1}$ on a neighborhood of the origin, with $\sigma(0)=0$, and assume it satisfies [...] where $q\geq 2$ is the order of the first nonlinear term. [...] These assumptions are relatively mild for smooth activations and are satisfied for several standard activation functions, including $\tanh$, $\operatorname{GeLU}$, and $\operatorname{SiLU/Swish}$.
```

> [!notation]
> - $u$ — a real number, the input of the activation.
> - $q$ — the order of the first nonlinear term of the activation at zero.
> - $c_q$ — the coefficient of that term.

## Remarks

- The ReLU does not satisfy it: it has no derivative at zero.
- The condition differs from [[Activation vanishing at zero with nonzero slope]], which asks for a Lipschitz derivative on the whole line and not for more derivatives near zero.
