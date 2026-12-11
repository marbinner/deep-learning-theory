---
type: definition
kind: property
summary: A property of a training run whose loss rises and does not return to the level it had before the rise, so that the run does not recover.
source: "[[dangelo2024why]]"
locator: "Section 3, Figure 8"
review: draft
---

A training run **diverges** when its training loss rises and does not return to the level at which it stood before the rise, so that the run does not recover. A divergence is thus a loss spike from which the run does not recover; the loss may keep rising or may stay at a high level.

```quote
Runs with a moderate LR $0.001$ (the default LR of Adam) without WD exhibit late-training divergence for all random seeds when using bfloat16. By comparison, training with float32 remains entirely stable. Importantly, we observe that the model does not recover after the loss spikes which contrasts with the loss spikes described in the Edge of Stability phenomenon (Cohen et al., 2021; Cohen et al., 2022).
```

## Remarks

- The word is used for two different observations in the literature. [[cohen2022adaptive]] calls the exponential growth of an iterate along one eigenvector of the local quadratic *divergence*, whether or not the run as a whole recovers; this note is about the run. The distinction matters when a paper says that training diverges above a learning rate: it may mean that the iterates leave every bounded region, or that the loss ends higher than it began.
- [[wortsman2023small]] uses *slow divergence* for the instabilities it studies, in which the loss grows over many steps rather than in a spike. By this definition a slow divergence is a divergence, and it is not a loss spike of the kind that recovers.
- A divergence is a property of one run at one set of hyperparameters. The same architecture and data may diverge at one learning rate or precision and train at another; [[dangelo2024why]] reports exactly this for the same model in bfloat16 and in float32.
