---
type: assumption
summary: "The parameters of a physics-informed neural network and the integrals of its residuals along the training path are uniformly bounded on the time interval, as the infinite-width convergence proof requires."
axis: regime
source: "[[wang2022when]]"
locator: "Theorem 4.4"
review: draft
---

Along the training path of gradient flow on the [[The residual loss of a physics-informed neural network|residual loss]], there are constants that bound, uniformly in the width and in time on the interval $[0, T]$: the parameters of the network, the sums of the boundary mismatches and of the interior residuals at the network over the sampled points, integrated over the path, so that

$$\sup_{t \in [0, T]} \lVert \theta(t) \rVert_\infty \le C, \qquad \int_{0}^{T\,} \Big\lvert \sum_{i=1}^{n_{\mathrm{b}}} \big( u(x_{\mathrm{b}}^{i}, \theta(\tau)) - g(x_{\mathrm{b}}^{i}) \big) \Big\rvert \, \mathrm{d}\tau \le C, \qquad \int_{0}^{T\,} \Big\lvert \sum_{i=1}^{n_{\mathrm{r}}} \big( \mathcal{A} u(x_{\mathrm{r}}^{i}, \theta(\tau)) - \nu(x_{\mathrm{r}}^{i}) \big) \Big\rvert \, \mathrm{d}\tau \le C,$$

with the constants not depending on the width.

```quote
there exists a constant $C>0$ such that all parameters of the network is uniformly bounded for $t\in T$, i.e. [...] where $C$ does not depend on $N$.
```

> [!notation]
> - $C$ — a bounding constant, the same letter in each bound; the source states one constant per condition.
> - $T$ — the length of the time interval on which the bounds hold.

## Remarks

- The bounds are uniform in the width: the constants do not grow with it, which is what lets the proof pass to the limit.
- The source states these as conditions (i) and (ii) of its Theorem 4.4, and Theorem 4.3 needs only condition (i); the interior residual there is the second derivative of the network on the one-dimensional model problem, written $\mathcal{A} u$ here.
- A bound on the residual at each time would imply the bound on its integral, so the assumption is a little weaker than it looks; the source states it as written.