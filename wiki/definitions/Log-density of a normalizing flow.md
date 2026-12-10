---
type: definition
kind: quantity
summary: The logarithm of the density of a flow at a point, equal to the log base density at the point's preimage minus the log absolute Jacobian determinant there.
source: "[[papamakarios2021normalizing]]"
locator: "Eq. (3) and Eq. (28)"
uses: ["[[Normalizing flow]]"]
review: draft
---

The **log-density of a normalizing flow** at a point $x \in \mathbb{R}^d$ is

$$\log q(x) = \log \rho(z) - \log \lvert \det J(z) \rvert \qquad \text{where} \qquad z = T^{-1}(x),$$

with the [[Normalizing flow|flow]] of transformation $T$, base density $\rho$ and Jacobian $J$. It is the log-density of the base at the preimage of $x$, corrected by the volume by which the transformation stretches the space at that preimage. When the flow is a composition of transformations, the Jacobian determinant of the composition is the product of those of its factors, so the log-density of the composition is the log base density minus one term per transformation, each the log absolute determinant of a factor evaluated at the state where that factor acts. The cost is one log-determinant per transformation. The quantity is exact, not a bound and not a variational approximation: for a point $x$ and a flow, it is the logarithm of a density that integrates to one.

```quote
Equivalently, we can also write ${p}_{\mathrm{x}}({\mathbf{x}})$ in terms of the Jacobian of $T^{-1}$:

$${p}_{\mathrm{x}}({\mathbf{x}})={p}_{\mathrm{u}}\mathopen{}\left(T^{-1}\mathopen{}\left({\mathbf{x}}\right)\mathclose{}\right)\mathclose{}\,\left|\det J_{T^{-1}}\mathopen{}\left({\mathbf{x}}\right)\mathclose{}\right|.$$
```

## Remarks

- The source writes the density of the flow as `p_x`, the base density as `p_u` and the dimension as `D`; this note writes them $q$, $\rho$ and $d$, and quotes the source's symbols as code.
- With the inverse transformation at hand the log-density needs one pass and the log-determinant of the Jacobian at one point. The value is the logarithm of a normalized density, not of a density known only up to a constant.
- The log-density of a composition is a sum of terms, one per transformation, so a flow of many cheap transformations keeps the exact likelihood of the whole. The survey writes this in Eq. (28).