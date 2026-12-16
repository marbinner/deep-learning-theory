---
type: assumption
summary: "The data are a mixture of eight isotropic two-dimensional Gaussians with their means equally spaced around the unit circle and covariance 10^-4 I_2."
axis: data
source: "[[lin2018pacgan]]"
locator: "Section 3, 2D-ring"
review: draft
---

The **eight-Gaussian ring** is the data distribution used in the 2D-ring experiments: a mixture of eight isotropic two-dimensional Gaussian components with means equally spaced around the unit circle and covariance $10^{-4} I_2$ in each component.

```quote
The 2D-ring [63] is a mixture of eight two-dimensional spherical Gaussians with means $(\cos((2\pi/8)i),\sin((2\pi/8)i))$ and variances $10^{-4}$ in each dimension for $i\in\{1,\ldots,8\}$.
```

## Remarks

- The source writes the variance in each coordinate as `10^{-4}`; [[mazumdar2019finding]] writes the covariance of the same ring as `\Sigma=1e-4I_2`, and this note uses the covariance form. [[mazumdar2019finding]] uses the same ring in its GAN experiment (Section 5.2).
- The ring is a finite, known-mode distribution, so the number of modes a generator covers is a direct measure of [[Mode collapse (definition)|mode collapse]].
