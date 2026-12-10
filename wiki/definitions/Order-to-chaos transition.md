---
type: definition
kind: property
summary: The boundary in the plane of weight and bias variances at which the correlation map's fixed point at unit correlation changes stability, separating an ordered phase from a chaotic one.
source: "[[poole2016exponential]]"
locator: "Section 3, eq. (7) and the paragraph beginning 'Thus the equation'"
uses: ["[[Correlation of two inputs after l layers]]"]
review: draft
---

The **order-to-chaos transition** of a random network at initialization is the set of weight variances and bias variances at which the slope $\chi_1$ of the [[Correlation of two inputs after l layers|correlation map]] at a correlation of one equals one. On one side of it, the *ordered phase*, $\chi_1 < 1$: the fixed point at a correlation of one is stable, and any two inputs become more alike as they pass through the layers. On the other side, the *chaotic phase*, $\chi_1 > 1$: that fixed point is unstable, a second fixed point below one appears, and two inputs decorrelate with depth. The transition is a property of the initialization alone and says nothing about a trained network.

```quote
For any fixed, finite $\sigma_{b}$, as $\sigma_{w}$ increases three qualitative regions occur. [...] At larger $\sigma_{w}$, the strong weights overwhelm the biases and maximally de-correlate inputs to make them orthogonal, leading to a stable fixed point at $c^{*}=0$.

[...]

Thus the equation $\chi_{1}(\sigma_{w},\sigma_{b})=1$ yields a phase transition boundary in the $(\sigma_{w},\sigma_{b})$ plane, separating it into a chaotic (or ordered) phase, in which nearby points separate (or converge).
```

## Remarks

- The transition is also called the edge of chaos. [[poole2016exponential]] call the dynamics beyond it transient chaos, because a feedforward network has a finite depth and the chaotic separation lasts only for the layers that exist.
- [[poole2016exponential]] report that correlations typically take about twenty layers to approach their fixed point, while the squared length needs only four (their Section 3).
- With dropout there is no such transition: [[schoenholz2017deep]] show that the fixed point at a correlation of one ceases to exist for any dropout rate below one.
