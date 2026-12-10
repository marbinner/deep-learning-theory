---
type: result
summary: In a network whose output is unchanged when a layer's weights are scaled, one step of gradient descent with weight decay on those weights is one step on the normalized weights with the learning rate divided by the squared norm.
rigor: proved
kind: proposition
provenance: published
source: "[[vanlaarhoven2017l2]]"
locator: "Section 3.1"
assumes: ["[[Output invariant to a scaling of the weights]]", "[[Weight decay (definition)]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, initialization, objective, regime]
about: ["[[Weight decay]]"]
review: draft
---

Let the network satisfy [[Output invariant to a scaling of the weights]], so that its output, and with it the loss $\mathcal{L}$, is unchanged when the weight vector $v$ of a scale-invariant layer is multiplied by any positive constant. Write $v = \alpha\hat v$ with $\alpha > 0$ and $\lVert\hat v\rVert = 1$, so that $\alpha = \lVert v\rVert$.

One step of [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Weight decay (definition)|weight decay]] of strength $\lambda$ and learning rate $\eta$ is

$$v^+ = (1 - \eta\lambda)\,v - \eta\,\nabla_v \mathcal{L}(v) .$$

Since $\mathcal{L}(\alpha\hat v) = \mathcal{L}(\hat v)$, the chain rule gives $\nabla_{\hat v}\mathcal{L}(\alpha\hat v) = \alpha\,\nabla_v\mathcal{L}(v)$, and dividing the update by $\alpha$ leaves

$$\hat v^+ = (1 - \eta\lambda)\,\hat v - \frac{\eta}{\alpha^2}\,\nabla_{\hat v}\mathcal{L}(\hat v) .$$

The normalized weights therefore follow the same update with the learning rate $\eta/\lVert v\rVert^2$ and the same decay factor. The effective learning rate of a scale-invariant layer is $\eta/\lVert v\rVert^2$, and the decay, by keeping $\lVert v\rVert$ small, keeps it large.

```quote
We can imagine all updates being performed on a vector of weights $\mathbf{w}^{\prime}$ with norm 1, so $\alpha=\|w\|_{2}$ is the scale of the weights.
The effective learning rate in terms of the normalized $\mathbf{w}^{\prime}$ is then $\eta_{\text{eff}}=\eta/\|w\|_{2}^{2}$.
Which means that by decreasing the scale of the weights, weight decay increases the effective learning rate.
```

> [!notation]
> - $v$ — the weight vector of one scale-invariant layer, in place of the whole parameter vector $\theta$.

## Proof

In the source, Section 3.1, as an algebraic identity: the gradient of a function that is invariant to a scaling of its argument scales as the inverse of the scale, so the step on the normalized weights carries a learning rate divided by the squared scale. The source derives the same identity for momentum, and the analogous one, with the scale rather than its square, for the update rules that divide the gradient by its recent magnitude (Section 5 and Table 1).

## Remarks

- The identity is about one step and one layer. Over a run the norm changes, so the effective learning rate changes with it; the source models the norm as settling where the shrink from the decay balances the growth from the gradient noise, and finds a stationary norm of order the learning rate over the decay strength to the power one quarter for SGD (Section 4), which makes the effective learning rate of order the square root of the learning rate over the decay strength.
- The decay acts on the direction only through the factor $1-\eta\lambda$ that both updates share; it does not simplify the function the layer computes, because the layer computes the same function at every scale.
- The source writes the penalty with the coefficient `λ` and without the factor of one half this wiki uses; the effective learning rate does not depend on that convention.
