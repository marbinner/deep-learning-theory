---
type: definition
kind: quantity
summary: The learning rate that the normalized weights of a scale-invariant layer see, equal to the learning rate divided by the squared norm of the layer's weight vector.
source: "[[vanlaarhoven2017l2]]"
locator: "Section 3.1"
review: draft
---

Let a layer satisfy the invariance of [[Output invariant to a scaling of the weights]]: its output, and with it the loss $\mathcal{L}$, is unchanged when the weight vector $v$ of the layer is multiplied by any positive constant. Write $v = r \hat v$ with $r > 0$ and $\lVert \hat v \rVert = 1$, so that $r = \lVert v \rVert$. The **effective learning rate** of the layer is

$$\eta_{\mathrm{eff}} = \frac{\eta}{\lVert v \rVert^2},$$

where $\eta$ is the learning rate of [[Stochastic gradient descent (definition)|stochastic gradient descent]] on $v$: one step on $v$ with learning rate $\eta$ is one step on $\hat v$ with learning rate $\eta_{\mathrm{eff}}$.

```quote
We can imagine all updates being performed on a vector of weights $\mathbf{w}^{\prime}$ with norm 1, so $\alpha=\|w\|_{2}$ is the scale of the weights.
The effective learning rate in terms of the normalized $\mathbf{w}^{\prime}$ is then $\eta_{\text{eff}}=\eta/\|w\|_{2}^{2}$.
Which means that by decreasing the scale of the weights, weight decay increases the effective learning rate.
```

> [!notation]
> - $v$ — the weight vector of one scale-invariant layer, in place of the whole parameter vector $\theta$.
> - $r$ — the norm of the weight vector of the layer.
> - $\eta_{\mathrm{eff}}$ — the effective learning rate of the layer.

## Remarks

- The definition is about the direction of the weights: because the function does not change along the radial direction, the norm only sets the step that the direction takes.
- The source derives the same effective learning rate for stochastic gradient descent with momentum, and the form $\eta/\lVert v \rVert$ for RMSProp and Adam, which divide the gradient by the size of its recent values (Section 5 and Table 1).
- The source writes the weight vector as `w` and its norm as `\|w\|_2`; this note writes $v$ and $\lVert v \rVert$.
