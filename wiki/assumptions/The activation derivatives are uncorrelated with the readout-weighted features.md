---
type: assumption
summary: In a two-layer ReLU network with orthogonal inputs, the activation derivative of one example is uncorrelated with the readout-weighted features of another, so the off-diagonal sum of the readout block is half the full sum.
axis: trajectory
source: "[[shan2021theory]]"
locator: "Appendix D.1, Eq. (59)"
review: draft
---

In a [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network]] with orthogonal training inputs, the activation derivative of one example is uncorrelated with the readout-weighted features of another, so that for two different training inputs $x_i$ and $x_k$ the sum over units is approximately half of the output at $x_i$,

$$\sum_{j} D_j^k\, V_j\, \varphi(w_j^\top x_i) \approx \frac{1}{2} f(x_i).$$

The source uses this as an ansatz throughout its derivations for two-layer ReLU networks, and justifies it by the initial independence of the activation derivatives and the readout-weighted features, which it expects to persist while the parameter changes are small.

> [!notation]
> - $D_j^k$ — the derivative of the activation of unit $j$ at the training input $x_k$: one if the pre-activation is positive and zero otherwise.

```quote
Throughout the derivations for the training dynamics of two-layer ReLU networks, we make use of the following ansatz:

$$\forall\bm{x^{\mu}}\perp\bm{x^{\nu}},\forall t:\sum_{i}D_{i}^{\nu}\left(t\right)V_{i}\left(t\right)\phi_{i}^{\mu}\left(t\right)\approx\frac{1}{2}\sum_{i}V_{i}\left(t\right)\phi_{i}^{\mu}\left(t\right)=\frac{1}{2}f^{\mu}.$$

[...]

Given this, our ansatz will be true if $\{D_{i}^{\nu}\}_{i=1,...,M}$ and $\{V_{i}\left(t\right)\phi_{i}^{\mu}\left(t\right)\}_{i=1,...,M}$ are uncorrelated or weakly correlated.
```

## Remarks

- The source writes `D_i^\mu` for the derivative of the activation, `V_i` for the readout weight, `\phi_i^\mu` for the hidden feature and `M` for the width; this note writes $D_j^k$, $V_j$ and $\varphi(w_j^\top x_i)$.
- The ansatz is not proved: the source says that it tested it numerically and that proving it is left for future work.
- The condition is on the trajectory: it is the correlation at each time, which the source argues is weak when the dataset is isotropic and the number of examples and the width are large.
