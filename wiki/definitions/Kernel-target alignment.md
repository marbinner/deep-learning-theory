---
type: definition
kind: quantity
summary: The cosine between the tangent kernel on the training inputs and the kernel of the labels, which measures how much the kernel favours the target direction.
uses: ["[[Neural tangent kernel (definition)]]"]
source: "[[shan2021theory]]"
locator: "Eq. (3)"
review: draft
---

The **kernel-target alignment** of a network at time $t$ is

$$A_t = \frac{\left\langle yy^\top, \hat\Theta_t(X, X)\right\rangle_{\mathrm{F}}}{\left\lVert \hat\Theta_t(X, X) \right\rVert_{\mathrm{F}} \left\lVert yy^\top \right\rVert_{\mathrm{F}}} = \frac{y^\top \hat\Theta_t(X, X)\, y}{\left\lVert \hat\Theta_t(X, X) \right\rVert_{\mathrm{F}} \left\lVert y \right\rVert^2},$$

where $\hat\Theta_t(X, X)$ is the [[Neural tangent kernel (definition)|neural tangent kernel]] at the current parameters, evaluated on the $n$ training inputs, and $y$ is the vector of their labels. The numerator is the bilinear form of the kernel in the direction of the labels, and the denominator removes the size of the kernel, so $A_t$ measures the shape of the kernel and not its scale: it is the cosine between the kernel matrix and the rank-one label kernel $yy^\top$.

> [!notation]
> - $A_t$ — the kernel-target alignment at time $t$, a number in $[-1, 1]$.
> - $\mathrm{F}$ — the label of the Frobenius inner product and norm.

```quote
To quantify kernel alignment, it is useful to introduce the kernel alignment metric (Cortes et al., 2012).

$$A(t)=\frac{\left<\bm{y}\bm{y}^{\top},\bm{K}(\bm{\theta})\right>_{F}}{||\bm{K}(\bm{\theta})||_{F}||\bm{\bm{y}}\bm{y}^{\top}||_{F}}=\frac{\bm{y}^{\top}\bm{K}(\bm{\theta})\bm{y}}{||\bm{K}(\bm{\theta})||_{F}||\bm{\bm{y}}||^{2}}.$$
```

## Remarks

- The source writes `K(\theta)` for the tangent kernel at the parameters $\theta$, and `A(t)` for the alignment at time $t$; this note writes $\hat\Theta_t(X, X)$ and $A_t$ in the wiki's notation.
- The source attributes the metric to Cortes, Mohri and Rostamizadeh, "Algorithms for learning kernels based on centered alignment", and uses the uncentred form above.
- The labels are a vector here, so the definition is for a scalar output. For a network with several output heads the source uses one such number for each pair of heads, which is where [[Kernel specialization]] comes from.
