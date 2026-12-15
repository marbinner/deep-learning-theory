---
type: assumption
summary: The real-valued function applied to the discriminator's score is continuously differentiable and has nonzero derivative at every real argument.
axis: objective
source: "[[mescheder2018which]]"
locator: "Section 2.1"
review: draft
---

The function $\chi$ of the discriminator's score that defines the objective is continuously differentiable on $\mathbb{R}$ and satisfies

$$\chi'(t)\ne 0 \qquad \text{for every } t\in\mathbb{R}.$$

The source states this as a technical assumption for its analysis of the Dirac-GAN and of general GAN objectives of its form.

```quote
For technical reasons we assume that $f$ is continuously differentiable and
satisfies $f^{\prime}(t)\neq 0$ for all $t\in\mathbb{R}$.
```

> [!notation]
> - $\chi$ — the real-valued function applied to the discriminator's score; the source writes it `f`.

## Remarks

- The source writes the objective with the generator parameter `\theta` and the discriminator parameter `\psi`; this note keeps the parameters symbolic in words, as in [[Simultaneous gradient descent]].
- The assumption is used to show that zero is the unique equilibrium of the Dirac-GAN: the gradient vector field vanishes only at the zero parameter pair, because its components are a nonzero derivative of the loss times the other player's parameter.
- The negated logistic loss $\chi(t)=-\log(1+\mathrm{e}^{-t})$ satisfies it, since $\chi'(t)=(1+\mathrm{e}^{t})^{-1}>0$.
