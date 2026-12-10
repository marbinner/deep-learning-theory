---
type: assumption
summary: The training objective is a positive semidefinite quadratic near the minimum it ends at, with the Hessian possibly singular, so that the loss at the endpoint of training is the source's Assumption 4.
axis: objective
source: "[[kunin2024limiting]]"
locator: "Assumption 4"
review: draft
---

Near the end of training the loss is approximated by a quadratic with a positive semidefinite Hessian,

$$\mathcal{L}(\theta) = (\theta - \mu)^\top \frac{H}{2} (\theta - \mu), \qquad H \succeq 0,$$

around a local minimum $\mu$ of the loss, the Hessian allowed to be singular so that the loss can be flat in some directions.

```quote
Assumption 4 (Quadratic Loss). We assume that at the end of training the loss for a neural network can be approximated by the quadratic loss $\mathcal{L}(\theta)=(\theta-\mu)^{\intercal}\left(\frac{H}{2}\right)(\theta-\mu)$, where $H\succeq 0$ and $\mu$ is some unknown mean vector, corresponding to a local minimum.
```

> [!notation]
> - $\mu$ — the location of the minimum of the quadratic approximation of the loss.

## Remarks

- The source states the assumption twice, once in Section 7 and once in Appendix C with "$H \succeq 0$ is the training loss Hessian"; the quote is the Appendix C version, the longer of the two.
- The minimum is at the loss the network reaches, which need not be zero; this differs from [[Quadratic loss around a minimum with zero loss]], which fixes the loss at the minimum to zero, and from [[The training loss is quadratic at its minimum]], which requires the Hessian to be positive definite.
- The source argues the assumption is natural for a smooth loss that has settled into a deep local minimum, and that the Hessian being low rank near minima is harmless because the noise covariance shares its null space. It also states the tension itself: the Hessian at a trained point can have negative eigenvalues, which the positive semidefiniteness of $H$ rules out, and says further analysis is needed.
