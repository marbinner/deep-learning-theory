---
type: definition
kind: object
aliases: [Linear classifier]
summary: A predictor whose output is the inner product of the input with one weight vector.
axis: architecture
review: draft
---

A **linear predictor** has a weight vector $w \in \mathbb{R}^d$ as its parameters and gives an input $x \in \mathbb{R}^d$ the output

$$f(x; w) = w^\top x .$$

## Remarks

- There is no bias term. A constant is included by appending a coordinate that is one to every input.
- For labels in $\{-1, 1\}$ the predicted class is the sign of the output, and $y \, w^\top x$ is the margin of the example $(x, y)$.
- The definition fixes the class of functions and not how one of them is chosen: fitted by least squares it is [[Linear regression (definition)|linear regression]].
