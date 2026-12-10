---
type: result
summary: For a zero-mean multivariate Gaussian model with a full precision matrix, the score matching estimate is the inverse sample second-moment matrix, which is the maximum likelihood estimate.
rigor: proved
kind: theorem
provenance: published
source: "[[forbes2013linear]]"
locator: "Section 4.1, Theorem 1"
assumes: ["[[Score matching estimator]]", "[[Score matching objective]]", "[[Twice differentiable model density with a finite score moment and vanishing boundary values]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Score matching]]"]
uses: ["[[Score matching estimator]]"]
review: draft
---

Let the model be the zero-mean multivariate Gaussian on $\mathbb{R}^d$ with precision matrix $\Lambda$,

$$q_\Lambda(x) = \frac{\det \Lambda^{1/2}}{(2\pi)^{d/2}}\exp\left(-\frac{1}{2}x^\top \Lambda x\right),$$

with $\Lambda$ symmetric and positive definite. The score of the model is $r_\Lambda(x) = -\Lambda x$. Let

$$\hat\Sigma := \frac{1}{n}\sum_{i=1}^{n} x_i x_i^\top$$

be the second-moment matrix of the sample. If $\hat\Sigma$ is invertible, the minimizer of the sample objective of the [[Score matching estimator]] is

$$\hat\Lambda = \hat\Sigma^{-1},$$

which is also the maximum likelihood estimate of $\Lambda$.

```quote
If the subspace $L$ is a Jordan subalgebra then the SME is equal to the MLE. Furthermore, if $\Pi_{L}(W)$ is invertible we have

$$\hat{K}=\check{K}=\{\Pi_{L}(W)\}^{-1}.$$
```

> [!notation]
> - $\Lambda$ — the precision matrix of the zero-mean Gaussian model.
> - $\hat\Sigma$ — the sample second-moment matrix, $\frac{1}{n}\sum_i x_i x_i^\top$.

## Proof

The source treats Gaussian linear concentration models, whose densities are $\log p(x\mid K)=\{\log\det K-d\log(2\pi)-x^\top K x\}/2$ over a linear space of symmetric matrices, and proves Theorem 1 for a parameter space closed under the symmetrized product. The full space of symmetric matrices is such a space, so the theorem applies.

For this model the score is $r_\Lambda(x)=-\Lambda x$ and the Laplacian of the log-density is $-\operatorname{tr}\Lambda$, so the sample objective is the average of $-\operatorname{tr}\Lambda+\frac{1}{2}x_i^\top \Lambda^2x_i$. The source's estimating equation is the symmetrized product of $\Lambda$ with the sample second-moment matrix equal to the identity, which for symmetric $\Lambda$ gives $\Lambda\hat\Sigma=I_d$, hence $\Lambda=\hat\Sigma^{-1}$. The likelihood equation gives $\hat\Sigma=\Lambda^{-1}$, the same value, so the two estimators coincide.

## Remarks

- The source writes `p` for the input dimension, `K` for the concentration matrix, `W` for the scaled Wishart matrix and `θ̌`, `K̂` for the two estimates; this note writes $d$, $\Lambda$, $\hat\Sigma$ and $\hat\Lambda$. Its `SME` is the score matching estimator.
- The model has mean zero: the source's Gaussian linear concentration family fixes the mean at the origin. A Gaussian model that also estimates a mean is a larger model and is not covered here.
- The source's Theorem 1 is more general: for any parameter space closed under the symmetrized product, the score matching estimate and the maximum likelihood estimate of the concentration matrix are the same matrix. The full precision matrix is the case in which that space is all symmetric matrices.
- The estimate is positive definite only when $\hat\Sigma$ is invertible, which is why that condition is stated.