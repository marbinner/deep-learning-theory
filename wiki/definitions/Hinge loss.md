---
type: definition
kind: object
family: loss
aliases: [hinge loss, quadratic hinge loss]
summary: The loss of one example, the squared positive part of the gap between the margin and the product of the label and the output.
axis: objective
source: "[[geiger2019jamming]]"
locator: "Section II, Equation 9"
review: draft
---

The **hinge loss** (also called the quadratic hinge loss) of a training example with label $y$ and network output $f$ is the squared positive part of the **overlap** $\Delta$, the gap between the margin $\varepsilon$ and the product of the label and the output:

$$\ell(y,f) = \frac{1}{2}\max\bigl(0, \Delta(y,f)\bigr)^{2}, \qquad \Delta(y,f) = \varepsilon - y f.$$

The loss is zero exactly when the example is classified with a margin of at least $\varepsilon$, and grows quadratically with the shortfall when it is not. The training loss is its average over the training set.

```quote
Another common choice is the hinge loss, defined as $\ell(y,f)=\frac{1}{2}\Delta(y,f)^{2}\theta(\Delta(y,f))=\frac{1}{2}\max(0,\Delta(y,f))^{2}$, where we have introduced the data overlap $$\Delta(y,f)\equiv\epsilon-yf,$$ with $\epsilon>0$ being a constant. [...] In the hinge loss, the condition $\Delta_{\mu}=\Delta\left(y_{\mu},f(\mathbf{x}_{\mu};\mathbf{W})\right)<0$ ensures that the datum $\mu$ is satisfied — that is, correctly classified by a margin $\epsilon$. The data which do not respect this margin will be referred to as unsatisfied (not to be confused with misclassified data, for which $y_{\mu}f(\mathbf{x}_{\mu})<0$) — the number of such data will be denoted as $N_{\Delta}$.
```

> [!notation]
> - $\Delta$ — the overlap of one training example, $\varepsilon$ minus the label times the output.
> - $\varepsilon$ — the margin the [[Hinge loss]] asks of every example.

## Remarks

The source states the loss with a margin $\varepsilon$ and considers both a positive margin and the zero margin. The companion paper [[spigler2020jamming]] uses the margin $1$; the Geiger paper [[geiger2019jamming]] fixes it to $1/2$.
