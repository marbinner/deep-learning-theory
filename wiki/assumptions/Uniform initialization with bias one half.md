---
type: assumption
summary: The weights start uniformly in a range set by the in-degree of each neuron, and every bias starts at one half.
axis: initialization
source: "[[malach2019deeper]]"
locator: "Theorem 5"
review: draft
---

Every weight is drawn uniformly from $[-1/(2n_{\mathrm{in}}),1/(2n_{\mathrm{in}})]$, where $n_{\mathrm{in}}$ is the number of inputs of the neuron, and every bias is set to the fixed value $1/2$.

```quote
Assume we initialize a neural-network $\mathcal{N}_{{\bm{\mathsfit{W}}},{\bm{B}}}$
of depth $t$ and width $k$,
with weights initialized uniformly in
$[-\frac{1}{2n_{in}},\frac{1}{2n_{in}}]$ (where $n_{in}$ denotes the
in-degree of each neuron),
and biases initialized
with a fixed value $b=\frac{1}{2}$
```

> [!notation]
> - $n_{\mathrm{in}}$ — the number of inputs of a neuron: the in-degree of its vertex in the network.

## Remarks

- The source says the bias could be any value in $[0,1/2]$ with a similar result, and fixes $1/2$ for simplicity.
- The scale $1/n_{\mathrm{in}}$ keeps the pre-activation of a neuron of order one at initialization, so the network starts in the regime in which the gradient is computed.
