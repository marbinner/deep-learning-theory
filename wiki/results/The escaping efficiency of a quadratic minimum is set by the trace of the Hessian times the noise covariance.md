---
type: result
summary: "Under a quadratic approximation of the loss at a positive-definite minimum and constant Gaussian diffusion noise, the expected loss increase is a quarter of the trace of (I - exp(-2Ht)) times the noise covariance."
rigor: heuristic
provenance: published
source: "[[zhu2019anisotropic]]"
locator: "Section 3.1, Eq. (13), derived in Appendix A.2"
assumes: ["[[Quadratic loss near a minimum]]", "[[Gaussian gradient noise with a constant covariance]]", "[[Small constant learning rate]]", "[[The discrete update is approximated by a stochastic differential equation]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Escaping efficiency of a minimum under SGD]]"]
quantity: ["[[Escaping efficiency of a minimum under SGD]]"]
about: ["[[Escape from minima under SGD]]"]
review: draft
---

Let the training objective near a minimum $\theta_0$ be approximately the positive-definite quadratic of [[Quadratic loss near a minimum]], with Hessian $H$, and let the dynamics be the continuous-time approximation of [[Stochastic gradient descent (definition)|stochastic gradient descent]] with constant Gaussian diffusion covariance $C$. Then the [[Escaping efficiency of a minimum under SGD|escaping efficiency]] of the minimum at time $t$ is

$$\mathbb{E}\bigl[\mathcal{L}(\theta_t)-\mathcal{L}(\theta_0)\bigr]=\frac{1}{4}\operatorname{tr}\bigl((I-\exp(-2Ht))C\bigr)\approx\frac{t}{2}\operatorname{tr}(HC),$$

where the approximation holds for short times, when the linear term in $t$ dominates.

```quote
Nonetheless, focusing on the locally escaping process, we take the second-order approximation near the minima $\theta_{0}$, where $L(\theta)\approx L(\theta_{0})+\frac{1}{2}(\theta-\theta_{0})^{T}H(\theta-\theta_{0})$.
[...]
Further, assume $H$ is a positive definite matrix and the diffusion covariance matrix $\Sigma_{t}=\Sigma$ is constant for $t$.
Then Eq. (9) becomes an Ornstein-Uhlenbeck process,
[...]
The escaping efficiency of Eq. (12) could be explicitly obtained as

$$\mathbb{E}[L(\theta_{t})-L(\theta_{0})]=\frac{1}{4}\text{Tr}\left(\left(I-e^{-2Ht}\right)\Sigma\right)\approx\frac{t}{2}\text{Tr}\left(H\Sigma\right).$$
```

> [!notation]
> - $C$ — the positive semi-definite noise covariance matrix of the continuous-time dynamics; the source writes it `$\Sigma$`, which the wiki reserves for the covariance of the inputs.

## Derivation

The source starts from the Ornstein–Uhlenbeck process with drift $-H\theta$ and diffusion covariance $C$, with its minimum at the origin. Integrating the linear equation with the variation-of-constants formula gives a centered Gaussian $\theta_t$ whose covariance is the time integral of the propagated diffusion covariance. Taking the expectation of the quadratic loss $\frac{1}{2}\theta_t^\top H\theta_t$, using that $H$ is symmetric, and integrating a derivative of the matrix exponential gives the first form in the statement; expanding the matrix exponential in powers of $t$ gives the second. The calculation is Appendix A.2 of [[zhu2019anisotropic]].

## Remarks

- The identity is exact within the quadratic and constant-covariance approximation; the second form is its short-time expansion.
- As $t$ grows the quadratic approximation is no longer local, and the source introduces this quantity only as a local measure of the tendency to leave a minimum, not as the time to leave its basin.
- The same short-time indicator $\operatorname{tr}(HC)$ is the quantity that [[Anisotropic noise aligned with an ill-conditioned Hessian escapes faster than isotropic noise]] compares between anisotropic and isotropic noise.
