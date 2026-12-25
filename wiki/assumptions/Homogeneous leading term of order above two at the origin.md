---
type: assumption
summary: "Near the origin of the parameters the loss is a constant minus a homogeneous function of order above two, up to an error whose gradient is of higher order."
axis: objective
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-25"
about: ["[[Saddle-to-saddle dynamics]]", "[[Critical points and saddle points]]"]
review: draft
---

There are an order $L>2$ and a continuously differentiable function $Q:\mathbb{R}^p\to\mathbb{R}$ with a locally Lipschitz gradient and $Q(s\theta)=s^LQ(\theta)$ for all $s>0$, such that the loss without any penalty is

$$\mathcal{L}(\theta)=\mathcal{L}(0)-Q(\theta)+E(\theta),\qquad\lVert\nabla E(\theta)\rVert\le C\lVert\theta\rVert^{L-1+\delta}\quad\text{for }\lVert\theta\rVert\le\varrho,$$

with a continuously differentiable $E$ and positive constants $C$, $\delta$ and $\varrho$. The gradient of $\mathcal{L}$ is locally Lipschitz.

> [!notation]
> - $Q$ — the leading term of the fall of the loss near the origin.
> - $E$ — the rest of the loss.
> - $s$ — a positive factor by which all parameters are scaled.
> - $C$, $\delta$, $\varrho$ — positive constants that bound the gradient of the rest near the origin.

## Remarks

- The letter $L$ stands for the depth elsewhere, and for a network without biases and with small weights the order of the leading term usually is the depth.
- A deep linear network with $L\ge3$ layers under the squared loss meets the condition: $Q$ is the correlation of its output with the labels, and $E$ is half the mean square of its output, which has the order $2L$. So does, on finitely many examples or bounded inputs, a network without biases with $L\ge3$ layers and a smooth activation $\varphi$ with $\varphi(0)=0$ and $\varphi'(0)\ne0$. There $Q$ is that of the deep linear network with the same weights, times $\varphi'(0)^{L-1}$, and the gradient of the rest has at least the order $L$, so $\delta=1$ is enough.
- Two layers have $L=2$, which is excluded. If the inputs and the labels are correlated, the origin is then a strict saddle, and small weights grow exponentially.
