---
type: assumption
summary: The optimiser is stochastic gradient descent and training stops at the first epoch at which the network classifies every training example correctly.
axis: algorithm
source: "[[mingard2021sgd]]"
locator: "Section 3.1.2 and Appendix A.1.1"
review: draft
implies: ["[[Stochastic gradient descent (definition)]]", "[[Training stops at zero training error]]"]
---

Training runs by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the training sample and is halted at the first epoch at which the network has zero classification error on that sample, so that the parameters that are recorded are an interpolating solution reached by the first time the training error vanishes, and not a minimizer of the training objective.

```quote
We sample initial parameters $\theta_{i}$, from an i.i.d. truncated Gaussian distribution $\tilde{P}_{\textrm{par}}(\theta_{i})$, and train with the optimiser until the first epoch where the network has $100\%$ training classification accuracy [...] If SGD fails to achieve 100% accuracy on $S$ in a maximum number of iterations, we discard the run.
```

## Remarks

- The stopping rule is part of the algorithm: the same optimizer run to convergence or for a fixed number of epochs defines a different distribution over the parameters it returns.
- The stopping rule itself is defined for any optimiser and is recorded separately as [[Training stops at zero training error]]; this note adds that the optimiser is SGD.
- The source also reports experiments with the optimizer overtrained for a fixed number of epochs after zero error is reached, which it labels separately (Section 2.3 and Appendix A.1.1).
