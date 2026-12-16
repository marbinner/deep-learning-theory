---
type: assumption
summary: "The activation is continuous, nondecreasing, differentiable almost everywhere, has derivatives bounded below on compact intervals, and is Lipschitz."
axis: architecture
source: "[[frei2020agnostic]]"
locator: "Assumption 3.1"
models: ["[[Learning a single neuron]]"]
review: draft
---

The activation $\varphi$ is continuous, non-decreasing and differentiable almost everywhere. For every $\rho > 0$ there exists $\gamma > 0$ such that every derivative, and every subderivative at a point of non-differentiability, satisfies $\varphi'(z) \ge \gamma$ for $\lvert z \rvert \le \rho$. The activation is also Lipschitz: there is a constant $G_\varphi$ such that $\lvert \varphi(z_1) - \varphi(z_2) \rvert \le G_\varphi \lvert z_1 - z_2 \rvert$ for all $z_1, z_2$.

```quote
$\sigma$ is continuous, non-decreasing, and differentiable almost everywhere.
[...]
For any $\rho>0$, there exists $\gamma>0$ such that $\inf_{|z|\leq\rho}\sigma^{\prime}(z)\geq\gamma>0$.
If $\sigma$ is not differentiable at $z\in[-\rho,\rho]$, assume that every subderivative $g$ on the interval satisfies $g(z)\geq\gamma$.
[...]
$\sigma$ is $L$-Lipschitz, i.e. $|\sigma(z_{1})-\sigma(z_{2})|\leq L|z_{1}-z_{2}|$ for all $z_{1},z_{2}$.
```

> [!notation]
> - $\rho$ — the radius of the interval on which the derivative is bounded below.
> - $\gamma$ — the positive lower bound on the derivative on that interval.
> - $G_\varphi$ — the Lipschitz constant of the activation. The source writes `L`; this wiki keeps the letter `L` for the depth.
> - $z$, $z_1$, $z_2$ — arguments of the activation.

## Remarks

- The source writes the activation as `σ` and its Lipschitz constant as `L`; this note writes $\varphi$ and $G_\varphi$.
- The source notes that a continuous strictly increasing activation satisfies the derivative lower bound, and that the condition covers leaky ReLU, softplus, sigmoid and tanh but excludes the ReLU (Section 3.1).
