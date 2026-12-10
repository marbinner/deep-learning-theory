---
type: result
summary: "For a spike drawn uniformly from the sphere, no hypothesis test distinguishes the spiked covariance model from the unspiked one when the spike strength is below the BBP threshold."
rigor: proved
kind: theorem
provenance: published
source: "[[perry2018optimality]]"
locator: "Appendix N.1, from Theorem 5.7"
assumes: ["[[Spiked covariance model (definition)]]", "[[Spherical spike prior]]", "[[Proportional asymptotics]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
models: ["[[Spiked covariance model]]"]
frameworks: ["[[Random matrix theory]]"]
about: ["[[Spiked covariance model]]"]
review: draft
---

Let the inputs follow the [[Spiked covariance model (definition)|spiked covariance model]] with a single spike $\rho > 1$ and direction $u$, and assume the [[Spherical spike prior]]: $u$ is drawn uniformly from the unit sphere. Let the [[Proportional asymptotics]] hold, $p/n \to \gamma \in (0,\infty)$, and write $\beta = \rho - 1$ for the spike strength. If

$$\gamma > \beta^2, \qquad \text{that is} \qquad \rho < 1 + \sqrt{\gamma},$$

then the spiked model is contiguous to the unspiked model with covariance $I_p$. Consequently no hypothesis test distinguishes the two models with error tending to zero as $p, n \to \infty$: below the BBP threshold the spike cannot be detected, not only by the top eigenvalue but by any test.

> [!notation]
> - $\beta$ — the spike strength, $\rho - 1$: the excess variance along the spike direction.

```quote
Our lower bound for the spherical prior is obtained by combining Theorem 5.7 with the rate function of Proposition 5.5, along with the fact that $\lambda_{\mathcal{X}}^{*}=1$ for the spherical prior (Corollary 3.14). The result is that the PCA threshold is optimal (i.e. we have contiguity for all $\gamma>\beta^{2}$) for all $\beta\in(-1,\infty)$.
```

## Proof

In [[perry2018optimality]], Theorem 5.7 bounds the second moment of the likelihood ratio between the spiked and unspiked models. For the spherical prior its rate function is $-\frac{1}{2}\log(1-t^2)$ (Proposition 5.5), and the bound holds for every $\gamma > \beta^2$; a bounded second moment gives contiguity, so no test has both error probabilities tending to zero. Appendix N.1 carries out this check.

## Remarks

- The source writes the spike strength as `\beta`, the aspect ratio as `\gamma` and the spike as `x`; this note writes the spike direction as $u$ and keeps $\beta = \rho-1$. The source's spiked covariance is $I + \beta x x^\top$, which is the single-spike case of the definition with $\rho = 1+\beta$.
- Contiguity is the statement that no event has probability tending to zero under the unspiked model and probability bounded away from zero under the spiked one. It rules out a test whose two errors both vanish, but it does not say that the two models are the same.
- Combined with [[The sample eigenvalue of a spike leaves the bulk above the BBP threshold]], the result says that the BBP threshold is the detection threshold under the spherical prior: below it no test succeeds, and above it the top eigenvalue does.
- The source shows that the threshold is not optimal in general: for Wigner models with non-Gaussian noise PCA is sub-optimal for detection (Theorem 4.8), and for the Wishart model with a sparse Rademacher or negative Rademacher spike an inefficient maximum-likelihood test can succeed below the spectral threshold (Section 5). The result of this note is only for the spherical prior and the Gaussian model.
- The result is asymptotic and is stated for a fixed spike strength as $p$ and $n$ grow. It does not give the error of a test at finite $p$ and $n$, nor the best achievable exponent.

## See also

- [[Spiked covariance model]] — the model system this result is about.
- [[Spherical spike prior]] — the condition on the spike direction.
- [[The sample eigenvector of a spike aligns with its direction only above the BBP threshold]] — the eigenvector counterpart.
