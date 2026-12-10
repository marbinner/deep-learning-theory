---
type: assumption
axis: regime
summary: Both the number of units and the number of stored patterns of an associative memory are taken large, so that the cross-talk between patterns is Gaussian.
source: "[[krotov2016dense]]"
locator: "Section 2"
review: draft
---

The number of units $d$ and the number of stored patterns $P$ of a [[Hopfield network (definition)|Hopfield network]] are both large, and they grow together in the calculation, so that the sum of the contributions of the other memories to the input of one unit is treated as a Gaussian random variable. The capacity count of the dense associative memory is a statement of this limit.

```quote
Thus, the probability that the state of a single neuron is unstable (in the limit when both $N$ and $K$ are large, so that the noise is effectively gaussian) is equal to
```

## Remarks

- The source writes `N` for the number of units and `K` for the number of patterns; this note writes $d$, the wiki's size of the state, and $P$.
- The limit is what makes the cross-talk a Gaussian: at a fixed small number of units the fluctuations of the sum are not Gaussian, and the count is an approximation with a different constant.
