---
type: assumption
summary: The CNN models are trained with SGD with momentum or AdamW while learning rate and batch size are varied.
axis: algorithm
source: "[[taleghani2026accurate]]"
locator: "Section 5.2"
review: draft
---

The population of CNN models is trained with one of two optimizers, SGD with momentum and AdamW, and the learning rates span orders of magnitude while the batch sizes also vary across multiple random seeds. The source states that each point is a fully trained model after 30 epochs.

```quote
To ensure the models converged to distinct local minima with varying geometries, we systematically varied: optimizers (SGD and AdamW), and Hyperparameters (Learning rates spanning orders of magnitude and batch sizes) across multiple random seeds. Each point in our analysis represents a fully trained model (30 epochs).
```
