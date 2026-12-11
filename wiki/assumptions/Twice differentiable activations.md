---
type: assumption
aliases: [Twice differentiable activation, Smooth activation]
summary: Every activation of the network is twice continuously differentiable, and the derivative of the last layer's activation is bounded away from zero.
axis: architecture
source: "[[liu2022loss]]"
locator: "Section 4.2, and Theorem 4"
review: draft
---

Every activation $\varphi_l$ of the network is twice continuously differentiable on $\mathbb{R}$, and the derivative of the activation of the last layer is bounded below in absolute value by $\rho > 0$ at every point at which it is evaluated.

```quote
In the following analysis, we assume that the activation functions $\sigma_{l}$ are twice differentiable. Although this assumption excludes ReLU, but we believe the same results also apply when the hidden layer activation functions are ReLU. [...] Suppose that the last layer activation $\sigma_{L+1}$ satisfies $|\sigma^{\prime}_{L+1}(z)|\geq\rho>0$
```

> [!notation]
> - $\rho$ — the lower bound on the absolute value of the derivative of the last layer's activation.

## Remarks

- The source writes the activation of layer $l$ as `σ_l`, with the last layer `σ_{L+1}`; the wiki writes $\varphi_l$, and the last layer is $L$ here because the wiki counts the output layer as layer $L$.
- The condition excludes ReLU, and the source says it believes the results hold when the hidden layer activations are ReLU. A network with a linear output layer has $\rho = 1$.
- The source states the bound for every point, then relaxes it in a remark: it is enough that the derivative exceed $\rho$ at the values that the output neuron actually takes before the activation, which is the form written above.
