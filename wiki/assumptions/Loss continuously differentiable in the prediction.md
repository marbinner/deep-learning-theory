---
type: assumption
summary: The training loss has a continuous derivative with respect to the prediction of the network, the regularity that the classification of parametrizations needs.
axis: objective
source: "[[yang2021feature]]"
locator: "Section 3.2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The loss $\ell(f(x), y)$ of a prediction $f(x)$ and a label $y$ is continuously differentiable in the prediction, so that the derivative $\ell'(f(x), y)$ that the gradient of stochastic gradient descent contains is defined and continuous.

```quote
Below, for brevity, we say training routine to mean the package of learning rate $\eta n^{-c}$, training sequence $\{(\xi_{t},y_{t})\}_{t\geq 0}$,[...] and a loss function $\mathcal{L}(f(\xi),y)$ that is continuously differentiable in the prediction of the model $f(\xi)$.
```

## Remarks

- The condition is on the loss as a function of the prediction, not on the loss as a function of the parameters; the source's classification theorems need no more than this of the loss, and hold for any such loss.
- The source states it as part of what it calls a training routine, which also fixes the learning rate and the sequence of examples. Those are the algorithm and the data of the setup, and the wiki records them as their own conditions.
