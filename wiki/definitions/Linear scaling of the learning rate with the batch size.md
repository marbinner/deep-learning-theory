---
type: definition
kind: property
summary: Two training runs are linearly scaled when the batch size and the learning rate of the second are those of the first multiplied by the same factor, and the property is that their training curves coincide.
source: "[[goyal2017accurate]]"
locator: "Section 2.1"
review: draft
---

Two training runs are **linearly scaled** when the batch size and the learning rate of the second are those of the first multiplied by the same factor $\kappa$, every other hyperparameter being unchanged. The runs have the property of **linear scaling of the learning rate with the batch size** when, as a function of the number of epochs, they follow the same training curve and reach the same test accuracy. The source states the rule as an instruction rather than as a property: when the minibatch size is multiplied by $\kappa$, multiply the learning rate by $\kappa$.

```quote
Linear Scaling Rule: When the minibatch size is multiplied by $k$, multiply the learning rate by $k$.
```

> [!notation]
> - $\kappa$ — the factor by which the batch size and the learning rate are multiplied.

## Remarks

- The property is approximate in every measurement the wiki records: the curves agree closely, and the test accuracies agree within the variance between runs, not exactly.
- The source's reason for expecting it is that the $\kappa$ small steps and the one large step agree when the gradient does not change over the $\kappa$ steps (Section 2.1). That reason is a condition on the run and not part of the definition: it fails early in training, which the source addresses with a warmup, and beyond a batch size at which the accuracy degrades.
- A schedule that decays the learning rate by a factor $\kappa$ can be replaced step by step by a schedule that increases the batch size by $\kappa$, which is the same relation applied successively ([[smith2018decay]], Section 1).
