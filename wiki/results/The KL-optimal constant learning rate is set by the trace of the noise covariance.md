---
type: result
summary: Under the Gaussian-noise and quadratic-loss conditions, the learning rate that minimizes the KL divergence from the stationary distribution of SGD to a Gaussian posterior is set by the trace of the noise covariance.
rigor: proved
kind: theorem
provenance: published
source: "[[mandt2017stochastic]]"
locator: "Theorem 1"
assumes: ["[[Gaussian gradient noise with a constant covariance]]", "[[Quadratic loss near a minimum]]", "[[Small constant learning rate]]", "[[Stochastic gradient descent (definition)]]", "[[Infinite training time]]", "[[The discrete update is approximated by a stochastic differential equation]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[Stochastic differential equation approximations of SGD]]"]
review: draft
---

Let the objective be the average of the per-example losses, which is the negative log-joint divided by the number of training examples, quadratic near its minimum with Hessian $A$ positive definite, so that under the [[Quadratic loss near a minimum|quadratic-loss condition]] the posterior is Gaussian with covariance $A^{-1}/n$. Let the gradient noise be Gaussian with a [[Gaussian gradient noise with a constant covariance|constant covariance]] $Q$ of full rank, let the learning rate $\eta$ be [[Small constant learning rate|small and constant]], let the discrete update be [[The discrete update is approximated by a stochastic differential equation|approximated by a stochastic differential equation]], and let training run to [[Infinite training time|infinite time]], with batches of size $B$ and [[Stochastic gradient descent (definition)|stochastic gradient descent]].

Let $q$ be the stationary distribution of the [[Constant-step-size SGD has a Gaussian stationary distribution|Ornstein–Uhlenbeck approximation]], and let the posterior be the Gaussian with covariance $A^{-1}/n$. The constant learning rate that minimizes the Kullback–Leibler divergence from $q$ to the posterior is

$$\eta^\star=\frac{2B}{n}\,\frac{p}{\operatorname{tr}(Q)}.$$

It is proportional to the batch size over the sample size and to the number of parameters over the trace of the gradient noise covariance.

> [!notation]
> - $q$ — the stationary distribution of the Ornstein–Uhlenbeck approximation to constant SGD.

```quote
Under Assumptions
A1-A4, the constant learning rate that minimizes KL divergence
from the stationary distribution of constant SGD to the posterior is

$$\epsilon^{*}=\textstyle 2\frac{S}{N}\frac{D}{{\rm Tr}(BB^{\top})}.$$
```

## Proof

The source proves the theorem in Section 4.1. The stationary covariance satisfies the Lyapunov equation of [[Constant-step-size SGD has a Gaussian stationary distribution|the stationary result]], from which $\operatorname{tr}(A\Lambda)=\frac{\eta}{2B}\operatorname{tr}(Q)$ and $\log\det\Lambda=p\log(\eta/B)$ up to a constant. The Kullback–Leibler divergence between the two Gaussians is then, up to a constant, $\frac{\eta n}{2B}\operatorname{tr}(Q)-p\log(\eta/B)$, and minimizing over $\eta/B$ gives the formula.

## Remarks

- The source writes the learning rate as `$\epsilon$`, the batch size as `S`, the sample size as `N`, the number of parameters as `D` and the noise covariance as `$BB^\top$`; they are $\eta$, $B$, $n$, $p$ and $Q$ here.
- The divergence is the forward one, from the stationary distribution to the posterior; the source says the reverse divergence can be computed only when the Hessian and the stationary covariance commute.
- The source gives the corresponding full preconditioner in Theorem 2 and shows that it makes the stationary distribution the posterior exactly; [[Preconditioned constant-step-size SGD samples the Gaussian posterior]] records that result, and the scalar learning rate above is the optimal choice when only the step size is tuned.
- The source reads the formula as choosing the learning rate inversely proportional to the average of the diagonal entries of the noise covariance (Section 4.1).
