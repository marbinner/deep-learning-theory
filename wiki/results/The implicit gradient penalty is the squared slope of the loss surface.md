---
type: result
summary: The penalty of the modified loss of gradient descent is proportional to the square of the slope of the loss surface, the graph of the loss over parameter space.
rigor: proved
kind: proposition
provenance: published
source: "[[barrett2021implicit]]"
locator: "Proposition 3.3"
assumes: ["[[Gradient descent (definition)]]", "[[Sufficiently differentiable loss]]"]
uses: ["[[Backward error analysis of gradient descent]]", "[[Flatness (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Implicit gradient regularization]]"]
review: draft
---

Let $\mathcal{L}$ be the training objective and $\mathcal{S}$ its loss surface, the graph of the loss over parameter space, $\mathcal{S} = \{(\theta, \mathcal{L}(\theta)) : \theta\}$ in $\mathbb{R}^{p+1}$, where $p$ is the number of trainable parameters, as [[Notation for data and models]] declares it; the source writes $m$ for the parameter count. Let $s(\theta)$ be the slope of the surface at $\theta$: the tangent of the angle between the tangent plane of $\mathcal{S}$ at $(\theta, \mathcal{L}(\theta))$ and the parameter plane. Then the modified loss of [[Backward error analysis of gradient descent]] is

$$\tilde{\mathcal{L}}(\theta) = \mathcal{L}(\theta) + \frac{\eta}{4} s(\theta)^2 ,$$

so the penalty that a finite step size induces is the square of the slope of the loss surface: the modified loss penalizes the regions of the loss landscape that have large gradient values. The source states the proposition for the loss `E` and the step size `h`, as `E + (h/4) slope^2`. Its slope is the norm of the gradient, $s(\theta) = \lVert\nabla_\theta \mathcal{L}(\theta)\rVert$: Corollary A.6.1 of the source gives `slope = sqrt(m R_IG)`, and its `R_IG` is the mean squared gradient `(1/m) norm(grad E)^2` (Equation 4), so `slope^2 = m R_IG = norm(grad E)^2`.

> [!notation]
> - $\mathcal{S}$ — the loss surface: the graph of the training objective over parameter space.
> - $s(\theta)$ — the slope of the loss surface at $\theta$: the tangent of the angle between the tangent plane of the surface and the parameter plane.

```quote
The modified loss $\tilde{E}$ in Equation 2 can be expressed in terms of the loss surface slope as $\tilde{E}(\theta)=E(\theta)+\frac{h}{4}\operatorname{slope}^{2}(\theta)$.
```

## Proof

The source derives it from Theorem 3.1 and Corollary A.6.1: the slope of the loss surface equals `sqrt(m R_IG)`, the square root of `m` times the mean squared gradient, so the penalty of the modified loss is the square of the slope up to the constant $\frac{1}{4}$ (Proposition 3.3 and Appendix A.2 of the source).

## Remarks

- The slope of the loss surface is the norm of the gradient of the loss, not the sharpness: it measures how steep the loss is at a point, while the sharpness measures the curvature of the loss around it. A point can have a small gradient and large curvature, as at a minimum.
- The source reads the proposition as a bias towards flat minima: gradient descent with a larger step size implicitly minimizes the slope of the loss surface locally along with the loss itself (Prediction 2.2 of the source). The source notes that a loss surface can be built at odds with this, as a Mexican-hat surface whose minima are all equally flat.
- The proposition is a statement about the modified loss at every point, and not about where gradient descent ends up: the path towards flat minima is the prediction the source tests empirically ([[Gradient descent at larger step sizes reaches smaller relative gradient penalties]]).