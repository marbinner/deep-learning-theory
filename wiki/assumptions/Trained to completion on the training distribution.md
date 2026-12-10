---
type: assumption
summary: The model is trained until it nearly fits its training distribution, so that its in-distribution performance is close to optimal.
axis: algorithm
source: "[[zhou2023what]]"
locator: "Section 2"
review: draft
---

The model is trained until it performs near-optimally on its training distribution, and the question is what it does outside that distribution. This is a condition on the algorithm because it fixes how long training runs and what it is run to, not on the data or the architecture.

```quote
In this conjecture, and throughout the paper, we consider Transformers “trained to completion,” meaning trained to near-optimal performance on their training distribution. That is, we assume that in-distribution generalization is achieved nearly-optimally, and focus our attention on the induced out-of-distribution generalization.
```

## Remarks

- The condition is what separates a failure to fit from a failure to generalize: a model that has not fitted its training distribution says nothing about length generalization.
- In the experiments of [[zhou2023what]] the training examples are drawn fresh at every step from the training distribution, and the models are trained to convergence on it where possible (Section 4.1).
- The optimizer is a separate matter and is not fixed by this condition; the paper uses AdamW (Appendix B).
