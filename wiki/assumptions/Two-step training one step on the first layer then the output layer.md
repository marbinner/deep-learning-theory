---
type: assumption
aliases: [Pretrain the first layer, then fit the output layer]
summary: Training takes one large gradient step on the first layer of the network, then fits only the output layer, on a disjoint half of the samples.
axis: algorithm
source: "[[moniri2023theory]]"
locator: "Section 2.1"
review: draft
---

Training a two-layer network takes two steps on disjoint halves of the data. First, one gradient step of size $\eta$ on the first-layer weights from an initialization, the step being the learning rate times the gradient of the loss at the initial parameters. This forms the trained feature matrix $F$, the activations of the first layer on a second, disjoint half of the samples $\tilde X$. Then the output weights are fitted on those second samples by ridge regression with a penalty, and the first layer is not trained again.

```quote
we split the training data into two parts: $\mathbf{X}=[{\bm{x}}_{1},\dots,{\bm{x}}_{n}]^{\top}\in\mathbb{R}^{n\times d},{\bm{y}}=(y_{1},\dots,y_{n})^{\top}\in\mathbb{R}^{n}$ and $\tilde{\mathbf{X}}=[{\bm{x}}_{n+1},\dots,{\bm{x}}_{2n}]^{\top}\in\mathbb{R}^{n\times d},\tilde{\bm{y}}=(y_{n+1},\dots,y_{2n})^{\top}\in\mathbb{R}^{n}$.
```

> [!notation]
> - $F$ — the trained feature matrix after the gradient step, the activations of the first layer on the second half of the samples.
> - $\tilde X$ — the second, disjoint half of the training inputs, on which the output layer is fitted.

## Remarks

- The step is the feature-learning step: it moves the first layer toward the target, and the ridge regression then reads the target off the moved features. [[moniri2023theory]] and [[damian2022neural]] both take a first-layer step of this kind; their second step differs — ridge regression on a disjoint half in moniri, gradient descent on the same samples in damian. [[ren2024learning]] uses online SGD on the first layer in place of the single step.
- The sample splitting is part of the analysis: the gradient step and the ridge regression use disjoint data, which [[moniri2023theory]] says does not cover the case where both use the same data.
- It is the algorithm of [[One gradient step adds a spike per degree to the feature matrix]]; [[Gradient descent on a two-layer network learns a low-degree polynomial target]] takes one first-layer step of this kind but then trains the output layer by gradient descent on the same samples, not by ridge regression on a disjoint half.