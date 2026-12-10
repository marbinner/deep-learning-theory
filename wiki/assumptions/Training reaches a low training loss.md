---
type: assumption
aliases: [Loss at the minima, Training reaches low loss]
summary: Training from a random initialization reaches parameter vectors whose training loss is below a fixed low threshold, however the loss is written.
axis: trajectory
source: "[[draxler2018essentially]]"
locator: "Section 4"
review: draft
---

Training from a random initialization reaches a parameter vector $\theta \in \mathbb{R}^p$ with

$$\mathcal{L}(\theta) \le \tau$$

for a fixed threshold $\tau$ that is low on the scale of the loss. Nothing is assumed about the optimizer, the number of steps or the architecture: the condition is on what training returns, as [[Interpolation of the training data]] is.

> [!notation]
> - $\tau$ — the threshold: the level of the loss below which the region is considered.

## Remarks

- The condition is conditional on what training does, which nobody chooses: it says the run ends below the threshold, and nothing about how.
- The source takes this as given for the networks and data sets it trains, and its minima are "constructed from multiple random initialisations" ([[draxler2018essentially]], Section 4).
- The source writes the loss as `L`; it is $\mathcal{L}$ here.