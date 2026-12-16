---
type: assumption
summary: Stochastic gradient descent with a constant learning rate is modeled by the Itô stochastic differential equation obtained by sending the learning rate to zero with the piecewise-constant interpolated iterates.
axis: algorithm
source: "[[corlouer2026stochastic]]"
locator: "Section 2.2, Eq. (1) and Section 2.4"
uses: ["[[Stochastic gradient descent (definition)]]"]
review: draft
---

The discrete stochastic gradient descent iterates with batch size $B$ and constant learning rate $\eta$ are replaced by their continuous-time limit: as $\eta \to 0$, the piecewise-constant interpolation of the iterates converges to the Itô stochastic differential equation

$$\mathrm{d}\theta_t = -g(\theta_t)\,\mathrm{d}t + \sqrt{\eta\,\Lambda_B(\theta_t)}\,\mathrm{d}Z_t,$$

where $g(\theta_t)$ is the population gradient, $\Lambda_B(\theta_t)$ is the batch-gradient noise covariance and $Z_t$ is a Wiener process. The source writes the noise covariance as $\Sigma_b$ for batch size `b` and the Wiener process as `W_t`; the wiki reserves $\Sigma$ for the covariance of the inputs and $W$ for a weight matrix. The source states the martingale functional central limit theorem conditions under which this limit holds and takes this equation as the continuous-time model of stochastic gradient descent throughout.

```quote
Under the usual martingale functional CLT assumptions (uniform convergence of conditional quadratic variation and Lindeberg condition; see Appendix A.2), the piecewise-constant interpolation of $\{\theta_{k}\}$ with constant $\eta$ converges (as $\eta\to 0$) to the Itô SDE

$$d\theta_{t}=-\,g(\theta_{t})\,dt+\sqrt{\eta\,\Sigma_{b}(\theta_{t})}\,dW_{t},$$

(1)

with $W_{t}$ a Wiener process. Equation (1) is the continuous-time model of SGD that we will use throughout, and will refer to as anisotropic Langevin dynamics.
```

> [!notation]
> - $g(\theta_t)$ — the population gradient at $\theta_t$.
> - $\Lambda_B(\theta_t)$ — the batch-gradient noise covariance at $\theta_t$; the source writes it $\Sigma_b$ for batch size `b`.
> - $Z_t$ — the Wiener process; the source writes it `W_t`.

## Remarks

- The source states this as the standing assumption "Continuous-time model: We model SGD by the SDE in Equation 1, with state-dependent anisotropic noise" (Section 2.4), and notes in its limitations section that it ignores the effect of a finite learning rate (Section 6).
- The assumption fixes the algorithm limit only; the batch sampling distribution is a separate condition.
