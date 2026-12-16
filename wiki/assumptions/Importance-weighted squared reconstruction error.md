---
type: assumption
summary: The ReLU output model is trained on the importance-weighted mean squared reconstruction error, where each feature's squared error has its own weight.
axis: objective
source: "[[elhage2022superposition]]"
locator: "Experiment Setup: The Loss"
review: draft
---

The training objective is the weighted mean squared error between the feature vector and its reconstruction, where feature $j$'s squared error is multiplied by its importance weight. In the source's uniform-superposition experiments all importance weights are equal; in the non-uniform and correlated-feature experiments features may differ in importance.

```quote
Our loss is weighted mean squared error weighted by the feature importances
```

> [!notation]
> - $\iota_j$ — the importance of feature $j$: the nonnegative weight of its squared reconstruction error in the loss.

## Remarks

The source writes the importance weights as `I_i`; this note writes $\iota_j$ because `I` is the identity matrix and $i$ an example index in the wiki's notation. The source states the importance-weighted loss for its [[Superposition with a ReLU output model (definition)|ReLU output model]]; the paired data condition for the correlated-feature experiment is [[Correlated and anticorrelated feature sets]].
