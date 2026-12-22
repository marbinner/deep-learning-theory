---
type: assumption
summary: The weights of the convolutional and linear layers are multiplied at initialization by one common factor, which is varied over 0.01, 0.1, 1 and 10.
axis: initialization
source: "[[arbel2026peira]]"
locator: "Appendix G.12"
review: draft
---

At initialization the weights of all convolutional and linear layers are multiplied by one common factor, which takes the values $0.01$, $0.1$, $1$ and $10$ in different runs. The factor $1$ is the initialization that the network has anyway.

```quote
We vary the multiplier applied to convolutional and linear weights over three orders of magnitude, $\sigma_{0}\in\{10^{-2},10^{-1},1,10\}$.
```

## Remarks

- The source does not say from which distribution the weights are drawn before they are multiplied.
