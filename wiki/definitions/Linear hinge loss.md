---
type: definition
kind: object
aliases: [linear hinge loss]
summary: The loss of one example, the positive part of the gap between the margin and the product of the label and the output.
axis: objective
review: draft
---

The **linear hinge loss** of a training example with label $y$ and network output $f$ is the positive part of the gap between the margin $\varepsilon$ and the product of the label and the output:

$$\ell(y,f) = \max\bigl(0, \varepsilon - y f\bigr).$$

The loss is zero when the example is classified with a margin of at least $\varepsilon$, and it grows linearly with the shortfall when it is not. The training loss is its average over the training set.

> [!notation]
> - $\varepsilon$ — the margin the loss asks of every example.

## Remarks

- This is the [[Hinge loss]] without the square: the note of that name defines the quadratic hinge loss, $\tfrac{1}{2}\max(0, \varepsilon - y f)^{2}$.
