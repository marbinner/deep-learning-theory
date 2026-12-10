---
type: assumption
summary: The number of layers is large enough that the variance and the correlation of inputs have reached the exponential rate of approach to their fixed points.
axis: regime
source: "[[schoenholz2017deep]]"
locator: "Section 3, before Eq. (6)"
review: draft
---

The number of layers $L$ is large enough that the variance of one input and the correlation of two inputs approach their fixed points at the exponential rate that the linearization about those fixed points predicts. The statement is about that asymptotic rate; it says nothing about the first few layers, over which the variance reaches its fixed point.

```quote
We therefore anticipate that asymptotically $|q^{l}_{aa}-q^{*}|\sim e^{-l/\xi_{q}}$ and $|c^{l}_{ab}-c^{*}|\sim e^{-l/\xi_{c}}$ for sufficiently large $l$. Here, $\xi_{q}$ and $\xi_{c}$ define depth-scales over which information may propagate about the magnitude of a single input and the correlation between two inputs respectively.
```

## Remarks

- The condition is not the same as [[Depth to infinity]]: it asks only that the depth be past the transient. The scales are finite away from the edge of chaos; the correlation scale diverges at the edge. The source measures the scales by fitting exponentials over many orders of magnitude with depths of order a hundred (Figure 2).
- The source states the approach as an asymptotic expansion about the fixed point and keeps the leading term, so the rate is exact only up to terms of second order in the distance from the fixed point (Section 3 and Appendix 7.1 to 7.2).
