---
type: definition
kind: object
family: activation
summary: "The hard sigmoid, a piecewise-linear, bounded stand-in for the logistic sigmoid that is constant outside the interval from -1 to 1."
axis: architecture
source: "[[courbariaux2015binaryconnect]]"
locator: "Section 2.2, Eq. (4)"
formula: "\\varphi(z) = \\operatorname{clip}\\left(\\frac{z+1}{2}, 0, 1\\right) = \\max\\left(0, \\min\\left(1, \\frac{z+1}{2}\\right)\\right)"
smooth: no
monotone: yes
bounded: yes
positively-homogeneous: no
polynomial: no
gated: no
variant-of: "[[Logistic sigmoid]]"
review: draft
---

The **hard sigmoid** is the activation function

$$\varphi(z) = \operatorname{clip}\left(\frac{z+1}{2}, 0, 1\right) = \max\left(0, \min\left(1, \frac{z+1}{2}\right)\right),$$

where $z$ is the pre-activation of a unit and $\operatorname{clip}$ returns its first argument clipped to the interval given by its next two arguments. It is a piecewise-linear stand-in for the [[Logistic sigmoid|logistic sigmoid]]: it rises with slope $1/2$ from $\varphi(-1) = 0$ to $\varphi(1) = 1$, and is constant outside $[-1, 1]$. [[courbariaux2015binaryconnect|Courbariaux et al. 2015]] use it as the probability with which a real-valued weight is binarized to $+1$, and say they use it rather than the soft sigmoid because it is far less computationally expensive.

```quote
where $\sigma$ is the “hard sigmoid” function:

$$\sigma(x)={\rm clip}(\frac{x+1}{2},0,1)=\max(0,\min(1,\frac{x+1}{2}))$$

(4)

We use such a hard sigmoid rather than the soft version
because it is far less computationally expensive (both in software and
specialized hardware implementations) and yielded excellent results in our experiments.
It is similar to the “hard tanh” non-linearity introduced by 23.
It is also piece-wise linear and corresponds to a bounded form of the rectifier [24].
```

> [!notation]
> - $z$ — the pre-activation of a unit: the real number to which the activation is applied.
> - $\operatorname{clip}$ — the function that returns its first argument clipped to the interval whose ends are its next two arguments.

## Remarks

- The source writes the function as `σ` and its argument as `x`; this note writes the activation as $\varphi$, the wiki's symbol for an activation, and calls the argument the pre-activation $z$.
- The function is constant on $(-\infty, -1]$ and on $[1, \infty)$ and linear with slope $1/2$ between them. Its derivative is therefore $0$ on $(-\infty, -1)$ and on $(1, \infty)$ and $1/2$ on $(-1, 1)$, and the function is not differentiable at $-1$ or at $1$.
- The source describes the function as similar to the "hard tanh" non-linearity and as a bounded form of the rectifier, and uses it as the probability of the stochastic binarization of the weights (Section 2.2). It reports no experiment with the function as the activation of a unit.
