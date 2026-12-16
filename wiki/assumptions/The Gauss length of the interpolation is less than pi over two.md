---
type: assumption
summary: The Gauss length of the output-space interpolation curve is less than pi/2.
axis: trajectory
source: "[[lucas2021analyzing]]"
locator: "Theorem 3, Section 3.3"
review: draft
---

The [[Gauss length]] of the smooth curve $z$ in output space is less than $\pi/2$:

$$\int_0^1 \sqrt{\langle \partial_\alpha \hat v(\alpha), \partial_\alpha \hat v(\alpha) \rangle} \, \mathrm{d}\alpha < \frac{\pi}{2} .$$

```quote
If the Gauss length of $\mathbf{z}$ is less than $\pi/2$, then $\mathcal{L}\circ\mathbf{z}(\alpha)$ is monotonically decreasing in $\alpha$.
```

> [!notation]
> - $z$ — the curve in output space; the source writes it `\mathbf{z}`.
> - $\hat v$ — the normalized tangent vector of $z$.
> - $\alpha$ — the interpolation coefficient, in $[0,1]$.

## Remarks

- The source notes that this sufficient condition is not necessary: a curve that spirals towards the minimum decreases monotonically yet can have arbitrarily large Gauss length ([[lucas2021analyzing]], Appendix A).
- The threshold $\pi/2$ is where the normalized tangent can turn through a right angle, as in the bowl analogy of Section 3.3.
