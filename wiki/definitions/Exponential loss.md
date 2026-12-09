---
type: definition
kind: object
aliases: [Exp-loss]
summary: The loss on one example that is the exponential of minus its margin.
axis: objective
review: draft
---

For labels $y \in \{-1, 1\}$ and a predictor $f$, the **exponential loss** of an example with margin $u = y f(x; \theta)$ is

$$\psi(u) = \exp(-u) ,$$

and the training loss is its sum over the training examples, $\mathcal{L}(\theta) = \sum_{i=1}^n \exp\bigl(-y_i f(x_i; \theta)\bigr)$.

> [!notation]
> - $\psi$ — the margin loss, a function of the margin $u$ of one example.
> - $u$ — the margin of one training example.

## Remarks

- The loss is positive and decreases to zero as the margin grows. On data that the predictor can separate, the training loss therefore has no minimizer: it approaches zero only as the margins grow without bound.
- Its negative derivative is again $\exp(-u)$, which is an exponential tail in the sense of [[smooth decreasing loss with an exponential tail]]. The derivative is not Lipschitz on the whole line, so the loss does not meet the smoothness part of that condition.
