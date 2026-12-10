---
type: assumption
aliases: [Extensive width and quadratic sample count]
summary: The input dimension, the width of the model and the number of samples grow to infinity together, the width like the dimension and the sample count like its square, with both ratios converging.
axis: regime
source: "[[maillard2024bayes]]"
locator: "Section 1"
review: draft
---

The input dimension $d$, the width $m$ of a one-hidden-layer model and the number of training samples $n$ go to infinity together, with the width growing like the dimension and the sample count like its square, and with both ratios converging to finite positive constants,

$$d \to \infty, \qquad \frac{m}{d} \to \text{a constant}, \qquad \frac{n}{d^2} \to \alpha .$$

The second ratio is the sample complexity of [[proportional asymptotics]] for a model whose sample count grows quadratically; the first fixes the model as having a width comparable to its input dimension rather than a fixed number of hidden units.

```quote
Reaching a closed-form expression for the Bayes-optimal sample complexity for target functions corresponding to multi-layer teacher neural networks is the next open and very challenging task. [...] Reaching an analytical explicit expression for the Bayes-optimal performance in this regime, for the target function in the form of a neural network of extensive width, is an open, challenging, theoretical problem that has not yet been solved even for a single hidden layer architecture.

Our contributions – In this paper, we step up to this challenge and derive a closed-form expression for the Bayes-optimal test error for a target/teacher function corresponding to a one-hidden layer neural network of extensive width, from quadratically many samples, for a particular case where the activation function (after the hidden layer) is quadratic.
```

## Remarks

- This is the regime in which a teacher network with a width comparable to its input dimension has a number of parameters quadratic in the dimension, so that the sample count has to be quadratic too before the target can be learned at all.
- It overlaps [[proportional asymptotics]] without being implied by it: the proportional limit lets $m/d$ and $n/d$ both converge, which would make $n$ grow like $d$ and not like $d^2$, while this one lets the ratio $n/d$ diverge. A statement under this condition names this note and not the proportional one.
- [[maillard2024bayes]] take this limit, and the limits in which the width is of order one and the sample count of order $d$, and in which both are of order one, as the two settings the earlier work on the same problem reached.
