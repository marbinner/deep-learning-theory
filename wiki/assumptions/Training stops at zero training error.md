---
type: assumption
summary: Training runs an optimiser on the training sample and is halted at the first epoch at which the network classifies every training example correctly.
axis: algorithm
source: "[[mingard2021sgd]]"
locator: "Section 3.1.2 and Appendix A.1.1"
review: draft
---

Training runs an optimiser on the training sample and is halted at the first epoch at which the network has zero classification error on that sample, so that the parameters that are recorded are those the optimiser has reached when the training error first vanishes, and not the parameters of a run trained to convergence.

```quote
For a given optimiser OPT (SGD or one of its variants), a DNN architecture, loss function (cross-entropy (CE) or mean-square error (MSE)), a training set $S$, and test set $E$, we repeat the following procedure $n$ times: We sample initial parameters $\theta_{i}$, from an i.i.d. truncated Gaussian distribution $\tilde{P}_{\textrm{par}}(\theta_{i})$, and train with the optimiser until the first epoch where the network has $100\%$ training classification accuracy [...] If SGD fails to achieve 100% accuracy on $S$ in a maximum number of iterations, we discard the run.
```

## Remarks

- The rule is defined for any optimiser, "SGD or one of its variants" (Section 3.1.2), and the source applies it to Adam, Adagrad, RMSprop and [[Adadelta]] as well (Section 5.2).
- The stopping rule is part of the algorithm: the same optimizer run to convergence or for a fixed number of epochs defines a different distribution over the parameters it returns.
- The source also reports experiments with the optimizer overtrained for a fixed number of epochs after zero error is reached, which it labels separately (Section 2.3 and Appendix A.1.1).
