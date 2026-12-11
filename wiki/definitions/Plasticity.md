---
type: definition
kind: property
summary: "The ability of a network to update its predictions in response to a wide array of new learning signals on the distribution it was trained on."
source: "[[lyle2023understanding]]"
locator: "Section 2.2, Eqs. (4) and (5)"
review: draft
---

**Plasticity** is the ability of a network to update its predictions in response to a wide array of possible learning signals on the input distribution it was trained on. It is measured by the loss that a fixed optimizer reaches on a new target after a fixed budget of steps, starting from the network's current parameters, subtracted from the loss of a baseline predictor; a network is the more plastic the lower that loss. The **loss of plasticity** over a training run is the fall of this quantity between the initial parameters and the parameters reached later in the run.

```quote
Plasticity, broadly construed, refers to a neural network’s ability to learn new things. [...] This work will leverage the formulation of Lyle et al. (2021), who define plasticity as the ability of a network to update its predictions in response to a wide array of possible learning signals on the input distribution it has been trained on.
```

## Remarks

- The source makes the measurement concrete: the new targets are drawn from a distribution over losses whose target functions are the outputs of randomly initialized networks, the baseline is the variance of the targets, and the optimizer is the one the network is being trained with, run for two thousand steps (Section 3.1). The difference from the baseline cancels, so only the relative change over a run is measured (Section 2.2).
- The definition is of a property of the parameters, not of the architecture: a large network may have the capacity to represent many functions and still be unable to reach them by gradient descent (Section 2.2).
- [[dohare2023maintaining]] use the word in the same sense without a measure: plasticity is the ability to keep learning from new data (Section 1). The comparison with a randomly initialized network of the same architecture is [[lyle2023understanding]]'s, not theirs (Section 2).
