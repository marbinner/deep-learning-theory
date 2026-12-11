---
type: assumption
summary: Training starts from the parameters of a model that conventional training has already brought near convergence, rather than from a random draw.
axis: initialization
source: "[[izmailov2018averaging]]"
locator: "Sections 3.2 and 4.1"
review: draft
---

The parameters that the procedure starts from are those of a model that conventional training with a decaying learning rate has already trained, for the whole budget or for a part of it, instead of a random initialization.

```quote
For VGG, Wide ResNet and Preactivation-ResNet models we first run standard SGD training for $\approx 75\%$ of the training budget, and then use the weights at the last epoch as an initialization for SWA with a fixed learning rate schedule.
```

## Remarks

- The condition fixes where the run starts and not how long it lasts; the budget and the point at which the procedure takes over belong to the statement of each result.
- The source also reports one experiment that trains from a random initialization with a constant learning rate (Section 4.4); that experiment is not covered by this condition.