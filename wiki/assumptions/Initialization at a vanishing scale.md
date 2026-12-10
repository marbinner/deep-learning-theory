---
type: assumption
summary: The parameters start at a multiple of a fixed point by a scale that goes to zero, and the statement is about the limit of that scale.
axis: initialization
source: "[[pesme2023saddle]]"
locator: "Section 2.1"
implies: ["[[Small initialization of the weights]]"]
review: draft
---

The parameters start at $\alpha \theta_0$, a fixed point $\theta_0$ multiplied by a scale $\alpha > 0$, and the statement is about the limit as $\alpha \to 0$. For a fixed time the trajectory then collapses to the initial point, so a statement under this condition follows the trajectory after a rescaling of time that grows as $\alpha$ shrinks.

```quote
We minimise the loss $F$ using gradient flow: [...] initialised at $u_{0}=\sqrt{2}\alpha\mathbf{1}\in\mathbb{R}_{>0}^{d}$ with $\alpha>0$, and $v_{0}=\mathbf{0}\in\mathbb{R}^{d}$. This initialisation results in $\beta_{0}=\mathbf{0}\in\mathbb{R}^{d}$ independently of the chosen weight initialisation scale $\alpha$.
```

> [!notation]
> - $\alpha$ — the scale of the initialization.

## Remarks

- The condition is the initialization alone. The rescaling of time that makes the limit non-trivial is part of the statement: a factor $\log(1/\alpha)$ in [[pesme2023saddle]], an escape time that grows as $-\log\alpha$ for depth two and as $\alpha^{-(L-2)}$ beyond in [[jacot2022saddle]].
- The two sources differ in the fixed point. In [[pesme2023saddle]] the output weights are $\sqrt{2}\alpha$ on every coordinate and the input weights are zero, so the predictor is exactly zero at the start. In [[jacot2022saddle]] the fixed point is a draw of independent standard normal parameters, so only the parameter vector is small and the network's output is not exactly zero.
- It implies [[Small initialization of the weights]]: a vanishing variance leaves the output of the network near zero at the start.
