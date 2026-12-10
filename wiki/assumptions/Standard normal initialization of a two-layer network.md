---
type: assumption
summary: The two weight matrices of a two-layer network start with independent standard normal entries, with no scaling by the width and no biases.
axis: initialization
source: "[[gromov2023grokking]]"
locator: "Section 2"
review: draft
---

At initialization every entry of $W^{(1)}$ and of $W^{(2)}$ is drawn independently from the standard normal distribution, $\mathcal{N}(0, 1)$. The weights are not scaled by the width of the layer below, and the network has no biases. This is the initialization the source uses for the two-layer network of [[Two-layer quadratic network (definition)|the quadratic network]] on every modular arithmetic task it trains.

```quote
At initialization the weights are sampled from the standard normal distribution $W^{(1)},W^{(2)}\sim\mathcal{N}(0,1)$.
```

## Remarks

- The wiki's [[Gaussian initialization of a fully connected network]] scales the variance of each layer by the width of the layer below and includes biases; this note is the different convention of the source, which keeps the variance fixed and drops the biases.
- The source writes the distribution over the whole matrices as `\mathcal{N}(0,1)`; entrywise independence is what the statement above says.
