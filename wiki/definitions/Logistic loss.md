---
type: definition
kind: object
summary: The loss of a binary classifier on the margin, the negative logarithm of one plus the exponential of minus the margin.
axis: objective
source: "[[mignacco2020dynamical]]"
locator: "Section 2, the paragraph after Eq. (6)"
review: draft
---

The **logistic loss** of a binary classifier on an example with label $y\in\{-1,1\}$ and margin $v=y\,f(x)$ is

$$\ell(v)=\log\bigl(1+\mathrm{e}^{-v}\bigr).$$

> [!notation]
> - $v$ — the margin of an example: the label times the output of the classifier.

```quote
However, for concreteness, in the result section we will focus on the logistic loss $\ell(v)=\ln\left(1+e^{-v}\right)$.
```

## Remarks

- The source writes the loss of the margin as `\Lambda(y,h)=\ell(y\phi(h))`, with `\phi` the activation of the network and `h` the scaled output `w^T x / sqrt(d)`; this note states the loss of the margin itself.
- It is decreasing and convex in the margin, and it tends to zero as the margin grows, so it drives the weights to grow without bound on separable data.
