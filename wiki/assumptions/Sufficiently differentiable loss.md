---
type: assumption
aliases: [Smooth loss, Sufficiently differentiable loss with bounded gradient]
summary: The training objective is sufficiently differentiable on the parameter space, the only hypothesis the backward error analysis of gradient descent states for the modified loss.
axis: objective
source: "[[barrett2021implicit]]"
locator: "Theorem 3.1"
review: draft
---

The training objective is sufficiently differentiable on the parameter space, as gradient descent needs and as the backward error analysis of the implicit gradient penalty assumes for the modified loss it derives. This is the only hypothesis the theorem states; the analyticity and the bounded gradient of the moderate learning rate regime are conditions on the regime in which the modified equation approximates gradient descent, not hypotheses of the theorem.

```quote
Let $E$ be a sufficiently differentiable function on a parameter space $\theta\in\mathbb{R}^{m}$. The modified equation for gradient flow (Equation 5) is of the form [...] where $\widetilde{E}=E+\lambda R_{IG}$ is the modified loss introduced in Equation 2.
```

## Remarks

- The statement of the modified loss itself needs only this differentiability; the approximation of the steps of gradient descent by the modified flow holds in the moderate learning rate regime ([[Moderate learning rate regime]]), where the gradient is analytic and bounded on a ball around the initialization.
- For a least squares loss of a network with smooth activations, the analyticity holds where the activations are smooth; the source states no separate condition on the data or on the labels.
