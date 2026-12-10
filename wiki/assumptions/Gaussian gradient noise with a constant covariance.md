---
type: assumption
summary: The stochastic gradient is the full gradient plus Gaussian noise whose covariance is a constant matrix divided by the minibatch size.
axis: algorithm
source: "[[mandt2017stochastic]]"
locator: "Section 3.2, Assumptions 1 and 2"
review: draft
---

The stochastic gradient on a minibatch of size $B$ is the full gradient plus Gaussian noise whose covariance is $Q/B$, where the noise covariance $Q$ of one example is a positive semi-definite matrix that does not depend on the parameters. The Gaussian form is the central limit theorem applied to a sum of independent contributions, and the constancy holds while the iterates stay in a region small enough that the noise covariance does not change.

```quote
Observe that the stochastic gradient is a sum of $S$ independent, uniformly sampled contributions. Invoking the central limit theorem, we assume that the gradient noise is Gaussian with covariance $\frac{1}{S}C(\theta)$, hence [...] We assume that the covariance matrix $C(\theta)$ is approximately constant with respect to $\theta$. As a symmetric positive-semidefinite matrix, this constant matrix $C$ factorizes as $C(\theta)\approx C=BB^{\top}$.
```

> [!notation]
> - $Q$ — the covariance of the gradient noise of one example: the matrix that the source writes as $BB^{\top}$.

## Remarks

- The source writes the minibatch size as `S` and the noise covariance as `BB^T`; they are $B$ and $Q$ here, because $B$ is the batch size in this wiki and $S$ is the training sample.
- The assumption is about the noise of the stochastic gradient, not about the noise of the labels; it is a condition on the algorithm.
