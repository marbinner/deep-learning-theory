---
type: assumption
summary: The estimate is the principal eigenvector of the weighted empirical covariance matrix of the measurements, with the pre-processing function of the source.
axis: algorithm
source: "[[mondelli2019fundamental]]"
locator: "Theorem 4, Eq. (43); Remark 2, Eq. (48)"
review: draft
---

The estimate $\hat\theta$ of the signal is the principal eigenvector of the weighted empirical covariance matrix

$$D = \frac{1}{n}\sum_{i=1}^{n} T_{\mathrm{pre}}(y_i)\, x_i x_i^\top, \qquad T_{\mathrm{pre}}(y) = \frac{\max(y,0) - 1}{\max(y,0) + \sqrt{2\omega} - 1},$$

where $\omega = n/d$ is the number of samples per dimension ([[Proportional growth of the sample and the input dimension]]). The estimate uses no optimization: it is one eigenvector computation, and it is the spectral estimator of the source.

```quote
Given the measurements $\{y_{i}\}_{1\leq i\leq n}$, we construct the matrix ${\bm{D}}_{n}$ as $${\bm{D}}_{n}=\frac{1}{n}\sum_{i=1}^{n}\mathcal{T}(y_{i}){\bm{a}}_{i}{\bm{a}}_{i}^{{\mathsf{T}}},$$ (43) where $\mathcal{T}:\mathbb{R}\to\mathbb{R}$ is a pre-processing function.
```

> [!notation]
> - $D$ — the weighted empirical covariance matrix of the measurements.
> - $T_{\mathrm{pre}}$ — the pre-processing function applied to a label before the outer product.
> - $\hat\theta$ — the estimate of the signal: the principal eigenvector of $D$.

## Remarks

- The source writes the design vectors `a_i` and the pre-processing function `\mathcal{T}`; this note writes the inputs $x_i$ of [[Gaussian design for phase retrieval]] and the function $T_{\mathrm{pre}}$. The formula for $T_{\mathrm{pre}}$ is Eq. (48) of the source, with the source's `\delta` written $\omega$.
- The condition is a condition on the algorithm: it says which estimate the result is about, not that every estimator attains the correlation.
- The source proves that below its spectral threshold no pre-processing function attains the correlation (Theorem 4), so the condition is the optimal spectral method.
