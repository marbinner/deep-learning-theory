---
type: assumption
summary: The activation is differentiable, has derivative in a fixed interval inside (0, 1], is bounded by its argument in absolute value, and has Lipschitz derivative.
axis: architecture
source: "[[jacot2024wide]]"
locator: "Assumption 4.2"
review: draft
---

The activation $\varphi$ is differentiable and, for fixed constants $\gamma \in (0,1)$ and $\beta \ge 1$, satisfies

$$\varphi'(z) \in [\gamma, 1], \qquad \lvert \varphi(z)\rvert \le \lvert z\rvert \quad \text{for every } z\in\mathbb{R},$$

and $\varphi'$ is $\beta$-Lipschitz.

```quote
We make the following assumptions on the activation function $\sigma$ of the non-linear
layers.

#### Assumption 4.2 .

(Activation function)
Fix $\gamma\in(0,1)$ and $\beta\geq 1$.
Let $\sigma$ satisfy that:
(i) $\sigma^{\prime}(x)\in[\gamma,1]$, (ii) $|\sigma(x)|\leq|x|$ for every $x\in\mathbb{R}$, and (iii) $\sigma^{\prime}$ is $\beta$-Lipschitz.
```

> [!notation]
> - $\gamma$ — a fixed lower bound in $(0,1)$ on the derivative of the activation.
> - $\beta$ — the Lipschitz constant of the derivative of the activation.
> - $z$ — a real argument of the activation.

## Remarks

- The source writes the activation as `σ`; this wiki writes it $\varphi$.
- The condition allows the activation to differ between layers as long as every activation satisfies it. The source notes that a Gaussian-smoothed parametrized ReLU satisfies it and uniformly approximates the ReLU (Assumption 4.2 and equation (7)).
