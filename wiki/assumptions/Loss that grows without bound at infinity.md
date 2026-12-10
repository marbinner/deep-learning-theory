---
type: assumption
summary: The training loss grows without bound as the parameters tend to infinity, or the parameters are confined to a compact set, so the stationary distribution can be normalised.
axis: objective
source: "[[jastrzebski2018three]]"
locator: "Section 2.3, footnote 6"
review: draft
---

The training loss grows without bound as the parameters tend to infinity, or the parameters are confined to a compact set. The source gives an L2 penalty in the loss as an example of the first case.

```quote
Here we assume a weak regularity condition that either the weights belong to a compact space or that the loss grows unbounded as the weights tend to infinity, e.g. by including an L2 regularization in the loss.
```

## Remarks

- The condition makes the Gibbs–Boltzmann distribution normalisable: without it, the integral of the stationary density over the parameter space need not be finite.
- It is a condition on the loss as a function of the parameters, not on the data or the network; the source calls it a weak regularity condition.
