---
type: assumption
summary: Every update follows the gradient of the expected loss over the distribution of the sequences, by gradient descent with some step size or by gradient flow, with no noise from sampling batches.
axis: algorithm
source: "[[musat2025emergence]]"
locator: "Section 3.2, Assumption 2"
review: draft
---

The parameters move along the gradient of the population loss, which is the expectation of the loss over all sequences the task can produce. The update is a step of gradient descent $\theta\mapsto\theta-\eta\,\mathbb E[\nabla_\theta\mathcal L(\theta)]$ with any step size $\eta$, or its continuous-time version. No batch is sampled.

```quote
We assume the network is trained with gradient descent over the entire data distribution at every step:
```

## Remarks

- This is an idealisation of [[Online batches from the data distribution|training on fresh batches]] with very large batches. The gradient of a finite batch is the population gradient plus noise. An exact symmetry of the data distribution need not hold for one batch.
- [[musat2026invariant]] uses the same idealisation for its invariance theorem, for any step size (Corollary 1).
