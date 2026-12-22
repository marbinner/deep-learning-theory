---
type: result
summary: "In the diffusion model of SGD with one parameter, an invariant point attracts if the curvature of the loss plus half that of the diffusion coefficient is positive, and not if it is negative, so a maximum of the loss can attract."
rigor: proved
kind: theorem
provenance: published
source: "[[chen2023stochastic]]"
locator: "Theorem 4.1, proof in Appendix E.2; the example is in Section 4"
assumes: ["[[SGD modelled by a diffusion with the mean and covariance of its steps]]", "[[Slope and gradient noise of a one-parameter loss twice differentiable]]"]
independent-of: [data, target, architecture, regime]
shows: ["[[Stochastically attractive invariant set]]"]
uses: ["[[Gradient noise covariance]]"]
about: ["[[Stochastic collapse]]", "[[SGD noise]]"]
review: draft
---

Let one parameter $\theta\in\mathbb{R}$ follow the [[SGD modelled by a diffusion with the mean and covariance of its steps|diffusion model of stochastic gradient descent]]

$$\mathrm{d}\theta_t=-\mathcal{L}'(\theta_t)\,\mathrm{d}t+\sqrt{2D(\theta_t)}\,\mathrm{d}Z_t,$$

with the diffusion coefficient $D(\theta)=\frac{\eta}{2B}\,C(\theta)$, and let $\{0\}$ be invariant, so that $\mathcal{L}'(0)=0$ and $D(0)=0$. Let [[Slope and gradient noise of a one-parameter loss twice differentiable|$\mathcal{L}'$ and $D$ have two continuous derivatives, with $D''(0)>0$]]. Put

$$a=\mathcal{L}''(0)+\tfrac12 D''(0).$$

- If $a>0$, the point $0$ is [[Stochastically attractive invariant set|stochastically attractive]].
- If $a<0$, it is not.

Since $D''(0)>0$, the first case includes $\mathcal{L}''(0)<0$. A maximum of the loss is attractive if $\lvert\mathcal{L}''(0)\rvert<\frac12D''(0)$. The right side is proportional to $\eta/B$.

```quote
Define rate of attractivity $\alpha=\mathcal{L}^{\prime\prime}(0)+\frac{1}{2}D^{\prime\prime}(0)$. $A$ is stochastically attractive if $\alpha>0$, while it is not stochastically attractive if $\alpha<0$
```

> [!notation]
> - $Z_t$ — a standard Wiener process.
> - $D(\theta)$ — the diffusion coefficient: half the variance of the noise per unit of time.
> - $a$ — the rate at which the logarithm of $\lvert\theta_t\rvert$ falls near $0$.
> - $\mu$ — the growth rate of a small $\theta$ without noise in the example of the figure.
> - $\zeta$ — the size of the noise relative to $\lvert\theta\rvert$ in the example.

```figure
id: noise-collapse-quartic
title: Stationary density on a double well whose noise vanishes at the maximum
about: The loss is (θ² − μ)²/4 with μ = 1, so 0 is a maximum with curvature −1 and 1 is a minimum. The noise has size ζ|θ|, so D''(0) = ζ² and the threshold of the theorem is ζ² = 2. For ζ² < 2 the curve is the exact stationary density of a start with θ > 0. As ζ² grows its peak moves from 1 towards 0. From ζ² = 2 on the formula cannot be normalized, all mass is at 0, and no curve is drawn.
x: *θ* | 0 .. 2.5
y: density | 0 .. 3
control: s | noise *ζ*² | 0.1 .. 2.4 step 0.1 | 0.5
let: q = 2 / s - 2
let: norm = 0.5 * s^(1/s - 0.5) * gamma(1/s - 0.5)
series: stationary density | if(s < 2, x^q * exp(-x^2/s) / norm, nan)
rule: x = 1 | minimum of the loss
```

## Proof

Appendix E. Near $0$ the equation is $\mathrm{d}\theta=-\mathcal{L}''(0)\,\theta\,\mathrm{d}t+\sqrt{D''(0)}\,\theta\,\mathrm{d}Z$ to first order. By Itô's formula the logarithm of $\lvert\theta\rvert$ then has the drift $-\mathcal{L}''(0)-\frac12D''(0)=-a$. For $a>0$ the source shows that a small power of $\lvert\theta_t\rvert$ is a supermartingale near $0$, and a maximal inequality bounds the probability of ever reaching a given distance. For $a<0$ it changes variables so that the noise is constant, and shows that the process leaves a fixed neighbourhood of $0$ almost surely from every start other than $0$.

## Remarks

- **Why noise can attract.** The noise is proportional to the distance from $0$. If the distance rises by a tenth and then falls by a tenth, $1.1\times0.9=0.99$ of it is left. Equal relative moves up and down therefore shrink the distance. The logarithm of the distance falls at half the variance of the relative moves per unit of time.
- **The example of the source.** For $\mathcal{L}(\theta)=\frac14(\theta^2-\mu)^2$ with noise $\zeta\theta\,\mathrm{d}Z_t$ the theorem gives the threshold $\mu=\zeta^2/2$. The stationary density for a start with $\theta>0$ is
$$p(\theta)\ \propto\ \theta^{\,2\mu/\zeta^2-2}\,\exp\!\left(-\theta^2/\zeta^2\right)\qquad\text{if }\mu>\zeta^2/2,$$
  and all mass sits at $0$ otherwise. The formula was derived again for this note, by setting the probability flux to zero. The source prints another exponent of $\theta$ (its potential has the factor $2\mu/\zeta^2-2$ where $\mu-\zeta^2$ is correct), and that exponent does not agree with the source's own threshold.
- **What it is a theorem about.** The process is a stochastic differential equation at a fixed $\eta/B$, not stochastic gradient descent. The source says that the equation is not a limit of the algorithm, and leaves discrete steps for future work.
- **It is local, for all time.** The set keeps weights that start close enough, with high probability and for ever. The theorem gives no time to reach it from far away.
- The case $a=0$ is decided by higher derivatives, which the source does not treat.
- In a network the invariant set is not a point, and the curvatures change along it. [[An affine invariant set attracts the diffusion model of SGD if a curvature condition holds in every normal direction]] therefore asks for its condition at every point of the set.
- For discrete steps on a quadratic loss the sharp condition is a different one: [[Stochastic gradient descent with one noisy curvature converges to a critical point exactly if the mean logarithm of its step factor is negative]].
