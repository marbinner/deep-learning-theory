---
type: assumption
summary: Both layers of a two-layer network start with independent Gaussian entries whose variances are inversely proportional to the width of the layer below.
axis: initialization
source: "[[shan2021theory]]"
locator: "Appendix E.4"
review: draft
---

The first-layer weights have independent Gaussian entries with variance $1/d$, and the second-layer weights have independent Gaussian entries with variance $1/m$, where $d$ is the input dimension and $m$ is the width of the hidden layer. There are no biases.

```quote
The first layer weights $\bm{W}$ were initialized as i.i.d. Gaussian with variance $1/N$, and the second layer weights $\bm{V}$ where initialized as i.i.d. Gaussian with variance $1/M$.
```

## Remarks

- The source writes `N` for the input dimension and `M` for the hidden width; this note writes $d$ and $m$.
- The scaling is the one that keeps the variance of the pre-activations and of the output from growing with the width, as in [[Gaussian initialization of a fully connected network]].
