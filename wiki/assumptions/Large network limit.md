---
type: assumption
summary: The number of units grows without bound while the variance of each connection falls as its inverse, so the input to a unit from the network has fluctuations of order one.
axis: regime
source: "[[kadmon2015transition]]"
locator: "Abstract"
review: draft
---

The network is taken in the limit in which the number of units $N$ tends to infinity, with each connection distributed as before with variance $g^2/N$ ([[Random recurrent rate network]]). The mean number of connections per unit may also grow, so that the network may be sparse or dense, but the fluctuations of the input from the network remain of order one as $N$ grows. The transition and the critical behavior stated on this page are properties of this limit.

```quote
In the limit of infinitely large network, there is a sharp transition from a fixed point to chaos, as the synaptic gain reaches a critical value.
```

## Remarks

- The source assumes $N,K\gg 1$, where $K$ is the mean number of connections per unit, and allows the sparse and the dense case (Section II.1). This note states only the limit that makes the mean-field theory exact in the source's sense.
- The limit is what makes the transition sharp: at finite $N$ the quantities that vanish at the critical gain are small but nonzero.
