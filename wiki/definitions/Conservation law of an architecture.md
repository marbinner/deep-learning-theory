---
type: definition
kind: quantity
aliases: [Data-independent conservation law]
summary: A continuously differentiable function of the parameters that gradient flow keeps constant from every initialization and for every dataset, so that it belongs to the network and not to the data.
source: "[[tran2026conservation]]"
locator: "Section 2"
uses: ["[[Gradient flow (definition)]]"]
review: draft
---

Let $f(x;\theta)$ be a network with $c$ outputs, trained by [[gradient flow (definition)|gradient flow]] on the average of a loss $\ell$ over a dataset. A **conservation law** of the architecture is a continuously differentiable function $\chi$ of the parameters with

$$\chi(\theta_t) = \chi(\theta_0) \qquad \text{for every } t \ge 0, \text{ every initialization } \theta_0 \text{ and every dataset} .$$

For a loss that is twice continuously differentiable in the prediction, and whose gradients in the prediction span $\mathbb{R}^c$ as the label varies, this holds exactly if

$$\bigl\langle \nabla_\theta \, \chi(\theta), \nabla_\theta f_i(x;\theta) \bigr\rangle = 0 \qquad \text{for every } \theta, \text{ every input } x \text{ and every output } i = 1, \dots, c .$$

```quote
Specifically, they define $h$ to be a conservation law for $f$ if $h(\theta(t))=h(\theta(0))$ for every solution $\theta(\cdot)$ of the ODE (1), for any initialization, and for any dataset $\mathcal{D}\subset\mathcal{X}\times\mathcal{Y}$. They further restrict attention to functions $h\in\mathcal{C}^{1}(\Theta,\mathbb{R})$
```

> [!notation]
> - $c$ — the output dimension, the number of entries of a prediction $f(x;\theta)$; $f_i$ is its $i$-th entry.
> - $\chi$ — a function of the parameters that gradient flow keeps constant.

## Remarks

- A [[conserved quantity]] is constant along the gradient flow of one loss. A conservation law of an architecture is constant for every dataset, so fewer functions qualify.
- The definition is due to Marcotte, Gribonval and Peyré, as the source says. It is a condition on the gradients of the network at the points where the network is twice continuously differentiable in the parameters.
- The source writes the function `h`, which this wiki keeps for hidden states, and assumes throughout that the gradients of the loss span the output space.
