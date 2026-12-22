---
type: assumption
summary: "There is one parameter, the slope of the loss and the diffusion coefficient have two continuous derivatives, and the diffusion coefficient has positive curvature at the invariant point."
axis: objective
source: "[[chen2023stochastic]]"
locator: "Theorem 4.1"
review: draft
---

The model has one parameter $\theta\in\mathbb{R}$. The derivative $\mathcal{L}'$ of the training loss and the diffusion coefficient $D$ of the stochastic differential equation for $\theta$ are twice continuously differentiable, and $D''(0)>0$.

```quote
If we consider SGF with a smooth loss and diffusion in one-dimension, where without loss of generality we assume $A=\{0\}$ is an invariant set, [...] Suppose $\mathcal{L}^{\prime}(\theta):\mathbb{R}\to\mathbb{R},D(\theta):\mathbb{R}\to\mathbb{R}$ are $C^{2}$ functions such that $D^{\prime\prime}(0)>0$.
```

> [!notation]
> - $D(\theta)$ — the diffusion coefficient: half the variance of the noise per unit of time at $\theta$.

## Remarks

- If $\{0\}$ is preserved by the process, then $\mathcal{L}'(0)=0$ and $D(0)=0$. Since $D\ge0$, also $D'(0)=0$. Near zero the standard deviation of the noise is therefore proportional to $\lvert\theta\rvert$, with the factor $\sqrt{D''(0)}$.
- [[Smooth loss and gradient noise around an affine set of weights]] is the corresponding condition for a set in many dimensions.
