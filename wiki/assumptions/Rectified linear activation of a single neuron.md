---
type: assumption
summary: "The single neuron applies the rectified linear unit, the activation z maps to max(z, 0), to its pre-activation."
axis: architecture
source: "[[guo2024agnostic]]"
locator: "Section 1, Eq. (1)"
models: ["[[Learning a single neuron]]"]
review: draft
---

The single neuron uses the rectified linear unit,

$$\varphi(z) = \max(z, 0), \qquad z \in \mathbb{R}.$$

In a realizable problem the target neuron uses the same activation.

```quote
A ReLU neuron has two parameters—a vector $w\in\mathbb{R}^{d}$ and a bias $b\in\mathbb{R}$—and acts on an input $x\in\mathbb{R}^{d}$ via

$$\sigma(\left<x,w\right>+b),\text{ where for all }z\in\mathbb{R},\sigma(z)=\max\{z,0\}.$$
```

> [!notation]
> - $z$ — the argument of the activation.

## Remarks

- The source writes the activation as `σ`; this wiki writes $\varphi$.
- The ReLU is not differentiable at zero and is not strictly increasing, so it is excluded by [[Strictly increasing Lipschitz activation]].
