---
type: assumption
summary: Every weight is drawn independently from the uniform distribution on the interval from minus one to one, whatever the width of the layer.
axis: initialization
source: "[[malach2020proving]]"
locator: "Theorem 2.1 and Remark 2.2"
review: draft
---

Every weight of the network is drawn independently from the uniform distribution on $[-1,1]$. The interval is the same for every layer and every width: the weights are not scaled down as the layers grow wider.

```quote
Let $G$ be a network of width $\mathrm{poly}(d,n,l,\frac{1}{\epsilon},\log\frac{1}{\delta})$ and depth $2l$, where we initialize $W^{G(i)}$ from $U([-1,1])$. [...] We note that the initialization scheme of the network considered in Thm. 2.1 is not standard Xavier initialization. [...] Thus, the magnitude of the weights does not depend on the width of the network.
```

## Remarks

- The source gives the reason for the scale: an initialization that is scaled by the width keeps the variance of the gradient from depending on the size of the network, and here no gradient is computed.
- The source says that its theorem extends to any uniform distribution on an interval around zero after a rescaling of the output of the network.
