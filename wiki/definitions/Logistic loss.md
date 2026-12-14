---
type: definition
kind: object
summary: For a binary classifier with margin $v$, the logistic loss is $\log(1+\mathrm{e}^{-v})$. It equals $\log 2$ at zero margin.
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

```figure
id: binary-logistic-loss-margin
title: Logistic loss as a function of the margin
about: A prediction on the decision boundary has loss log 2. On the left the label and score have opposite signs. On the right increasing the margin drives the loss toward zero.
x: margin | -5 .. 5
y: loss | 0 .. 5.1
series: logistic loss | ln(1+exp(-x))
rule: x = 0 | decision boundary
```

## Remarks

- The source writes the loss of the margin as `\Lambda(y,h)=\ell(y\phi(h))`, with `\phi` the activation of the network and `h` the scaled output `w^T x / sqrt(d)`; this note states the loss of the margin itself.
- The loss is convex and decreases to zero as the margin increases. For an unregularized linear classifier that strictly separates a finite sample, scaling up the separating weights increases every margin. The infimum of the training loss is then zero, and no finite weights attain it.
