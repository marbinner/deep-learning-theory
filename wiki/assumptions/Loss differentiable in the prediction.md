---
type: assumption
summary: The loss is differentiable as a function of the prediction, the part of Du, Hu and Lee's condition on the loss that their proof uses.
axis: objective
source: "[[du2018algorithmic]]"
locator: "Section 2.1"
review: draft
---

The training loss $\ell(f(x), y)$ of a prediction $f(x)$ and a label $y$ is differentiable as a function of the prediction, for every label $y$.

```quote
Let $\ell:\mathbb{R}^{p}\times\mathbb{R}^{p}\to\mathbb{R}_{\geq 0}$ be a differentiable loss function. Given a training dataset $\left\{(\bm{x}_{i},\bm{y}_{i})\right\}_{i=1}^{m}\subset\mathbb{R}^{d}\times\mathbb{R}^{p}$, the training loss as a function of the network parameters $\bm{w}$ is defined as

$$\displaystyle L(\bm{w})=\frac{1}{m}\sum_{i=1}^{m}\ell\left(f_{\bm{w}}(\bm{x}_{i}),\bm{y}_{i}\right).$$
```

## Remarks

- The source states it of a loss $\ell$ of the prediction and the label that is differentiable in both. This note records differentiability in the prediction, which is the derivative that the proof of Theorem 2.1 takes when it differentiates the training loss with respect to the network's activations; the label is fixed by the training set.
- It is weaker than [[Loss continuously differentiable in the prediction]]: a loss that is continuously differentiable in the prediction is differentiable there, and not conversely.
- Differentiability of the loss does not make the training objective differentiable in the parameters: a ReLU network is not, at the kinks of its activation, and the flow is then the differential inclusion that [[Gradient flow (definition)]] states.
