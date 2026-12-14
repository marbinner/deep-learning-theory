---
type: assumption
summary: The inputs are independent draws from a centred Gaussian with covariance the identity scaled by the inverse input dimension.
axis: data
source: "[[xue2024final]]"
locator: "Section 3.1"
review: draft
---

The inputs $x_1, \dots, x_n \in \mathbb{R}^d$ are independent draws from the Gaussian distribution with covariance

$$\Sigma = \frac{I_d}{d},$$

so every coordinate has variance $1/d$ and the input has norm of order one. The scale is fixed by the input dimension and does not vary with it; [[Gaussian inputs with an isotropic covariance]] leaves the isotropic variance free, and this note is the case where it is $1/d$.

```quote
Suppose we have a training dataset $(\bm{X},\bm{y})$ where $\bm{X}=[\bm{x}_{1},\bm{x}_{2},\dots,\bm{x}_{n}]$ and $\bm{y}=[y_{1},y_{2},\dots,y_{n}]^{\top}$. Each input $\bm{x}_{i}\in\mathbb{R}^{d}$ is independently drawn from a Gaussian distribution $\mathcal{N}(0,\mathbf{I}_{d}/d)$.
```

## Remarks

- The test example is drawn from the same distribution, with its noiseless label (Section 3.1).
- The scaling is what keeps the risk of order one in the limit: with $d$ coordinates of variance $1/d$, the signal $x^\top\theta$ has variance $\lVert\theta\rVert^2/d$, which stays of order one for the target the source draws.
