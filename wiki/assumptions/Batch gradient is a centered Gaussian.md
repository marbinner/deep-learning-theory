---
type: assumption
summary: The error of the gradient on a random batch is a centered Gaussian with covariance the per-example gradient covariance over the batch size.
axis: algorithm
source: "[[kunin2024limiting]]"
locator: "Assumption 1"
review: draft
---

At the parameters of the run, the error of the gradient of [[Stochastic gradient descent (definition)|stochastic gradient descent]] on a batch of $B$ examples drawn uniformly from the training sample is a centered Gaussian random vector with covariance

$$\frac{1}{B}\,\Gamma(\theta),$$

where $\Gamma(\theta)$ is the covariance of the per-example gradient over the training sample: the batch gradient is a noisy version of the full gradient whose noise is Gaussian and whose variance falls with the batch size.

```quote
Assumption 1 (CLT). We assume the batch gradient is a noisy version of the true gradient such that $g_{\mathcal{B}}(\theta)-g(\theta)$ is a Gaussian random variable with mean $0$ and covariance $\frac{1}{S}\Sigma(\theta)$.
```

> [!notation]
> - $\Gamma(\theta)$ — the covariance of the per-example gradient over the training sample at the parameters $\theta$.

## Remarks

- The source writes the batch size as `S` and the covariance as `$\Sigma(\theta)$`; here they are $B$ and $\Gamma(\theta)$, the symbol the wiki uses for the per-example gradient covariance since $\Sigma$ is reserved for the covariance of the inputs.
- This is the classical central limit theorem applied to the batch average. The source's own appendix states that neither of the two conditions the central limit theorem needs is exactly met by [[Stochastic gradient descent (definition)|SGD]]: the examples of one epoch are weakly dependent, and the finite-variance condition is the one questioned by the heavy-tailed picture ([[simsekli2019tail]]); the assumption is the standing hypothesis under which the noise is treated as Gaussian.
- The assumption says the noise is Gaussian; it says nothing about the shape of $\Gamma(\theta)$, which the sources that use it assume further, as isotropic ([[Isotropic gradient covariance]]) or equal to the Hessian ([[Gradient covariance equal to the Hessian]]).
