---
type: assumption
summary: The neural tangent kernel evaluated on the training inputs is full-rank with finite positive singular values.
axis: [data, architecture]
source: "[[lucas2021analyzing]]"
locator: "Appendix D.1, assumption 2"
review: draft
---

The matrix $(1/n) J(\theta)^\top J(\theta)$ of the neural tangent kernel on the $n$ training inputs is full-rank with finite singular values:

$$0 < \lambda_{\min}\!\left(\frac{1}{n} J(\theta)^\top J(\theta)\right) \le \lambda_{\max}\!\left(\frac{1}{n} J(\theta)^\top J(\theta)\right) < \infty .$$

```quote
The neural tangent kernel, $\frac{1}{n}J(\bm{\theta})^{\top}J(\bm{\theta})$, is full-rank with finite singular values. I.e.,

$$0<\lambda_{\min}\left(\frac{1}{n}J(\bm{\theta})^{\top}J(\bm{\theta})\right)\leq\lambda_{\max}\left(\frac{1}{n}J(\bm{\theta})^{\top}J(\bm{\theta})\right)<\infty.$$
```

> [!notation]
> - $J(\theta)$ — the Jacobian of the network outputs on the training inputs with respect to the parameters $\theta$; the source writes it `J(\bm{\theta})`.
> - $\eta_{\mathrm{critical}}$ — the critical learning rate $2 / (\lambda_{\min} + \lambda_{\max})$ defined from the tangent kernel.

## Remarks

- This is condition 2 of [[lucas2021analyzing]], Appendix D.1. The source defines the critical learning rate as $2/(\lambda_{\min} + \lambda_{\max})$ from these two eigenvalues.
- Because it is a finite-sample matrix, the condition depends on the training inputs as well as on the parameterization.
