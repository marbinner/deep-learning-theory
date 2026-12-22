---
type: assumption
summary: The gradient of the loss in the prediction is Lipschitz with one constant for all labels, and at the prediction zero it is bounded by the same constant.
axis: objective
source: "[[chaintron2026infinite]]"
locator: "Section 2.1, Assumption 1"
review: draft
---

The loss $\ell(\hat y,y)$ is differentiable in the prediction $\hat y$, and there is a constant $\kappa_\ell$ such that for almost every label $y$ of the data distribution and all predictions $\hat y$ and $\hat y'$

$$\lVert\nabla_{\hat y}\ell(\hat y,y)-\nabla_{\hat y}\ell(\hat y',y)\rVert\leq \kappa_\ell\,\lVert\hat y-\hat y'\rVert,\qquad \lVert\nabla_{\hat y}\ell(0,y)\rVert\leq \kappa_\ell .$$

> [!notation]
> - $\kappa_\ell$ — the constant that bounds the gradient of the loss at zero and its Lipschitz constant in the prediction.
> - $\hat y$ — a prediction of the model, a vector if the output has several entries; $\hat y'$ is a second one.

```quote
The loss gradient is uniformly Lipschitz: [...] The activation satisfies $\rho\in C^{2}(\mathbb{R})$ and [...]
```

## Remarks

- The [[Squared loss|squared loss]] with bounded labels meets the condition, and so does the [[Cross-entropy loss|cross-entropy loss]] as a function of the logits, which the source uses in its experiments.
- The loss itself need not be Lipschitz or bounded.
- The source states the condition together with bounds on the data and on the activation, as one assumption with one constant `B`.
