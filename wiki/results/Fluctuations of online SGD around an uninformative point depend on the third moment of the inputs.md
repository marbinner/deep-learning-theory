---
type: result
summary: "Near a point of zero overlap, the fluctuations of online SGD on the scale of one over the root of the dimension have a limit that differs between Gaussian inputs and inputs with a non-zero third moment, even for spread-out weights."
rigor: proved
kind: theorem
provenance: published
source: "[[gheissari2025universality]]"
locator: "Theorem 1.8"
assumes: ["[[Class means plus independent noise coordinates with many moments]]", "[[Weights, teachers and class means spread over the coordinates]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]", "[[Single-index models (definition)]]", "[[Squared loss]]"]
models: ["[[Single-index models]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Fit a single-index model whose link is the sum of the second and the third Hermite polynomial, for the target as well as for the model, by online SGD on the squared loss with $\eta = c_\eta/d$. The target vector has all coordinates equal to $\rho/\sqrt d$. The input coordinates are independent draws from one distribution with mean zero, variance one and a non-zero third moment. Start from weights that are spread over the coordinates with the exponent $1/10$, at a distance of order $1/\sqrt d$ from the point of zero overlap at which the limit equation for Gaussian inputs rests.

If $\rho > 0$ is small enough, then the overlap and the squared norm, measured from this point and multiplied by $\sqrt d$, do not converge to the diffusion that is their limit for standard Gaussian inputs. No subsequence does.

```quote
Then for $\rho>0$ sufficiently small, (subsequential) limit points of the interpolated summary statistic trajectories $\widetilde{\mathbf{u}}^{d}_{t}=\widetilde{\mathbf{u}}(\theta_{\lfloor t\delta^{-1}\rfloor})$ do not equal to the limit under the i.i.d. $\mathcal{N}(0,1)$ feature distribution.
```

> [!notation]
> - $\rho$ — the norm of the target vector.

## Proof

Section 6 of the source. The projections are Gaussian up to a correction of order $1/\sqrt d$ that contains the third moment. In the equation of order one this correction vanishes. At a point where the drift is zero, the factor $\sqrt d$ turns it into a drift of order one.

## Remarks

- The theorem fixes the learning rate and the distribution of the inputs first, so how small $\rho$ has to be may depend on both.
- A random start whose squared norm is that of the uninformative point lies at this distance from it. The first phase of learning, in which the overlap leaves zero, therefore depends on more of the input distribution than its mean and covariance, although the later phase does not ([[The closed equations of online SGD do not depend on the noise distribution for spread-out weights]]).
- This is one example. The source expects the same to happen generically.
