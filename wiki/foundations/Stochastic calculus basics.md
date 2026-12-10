---
type: foundation
summary: Brownian motion, Itô's formula and the Fokker–Planck equation, the three tools that continuous-time accounts of training and of diffusion models are written in.
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> Brownian motion is a continuous random path whose increments over disjoint time intervals are independent and Gaussian, so that the squares of its small increments add up to the elapsed time; Itô's formula is the chain rule for functions of that path, with one extra second-order term; and the Fokker–Planck equation is the partial differential equation that the probability density of the path's state obeys.

**Stochastic calculus** is the calculus of random paths that have no derivative. A Brownian path is continuous but nowhere differentiable, so an integral against it cannot be a Riemann–Stieltjes integral, and a function of it does not obey the ordinary chain rule. The three objects on this page are what replace them: [[Standard Brownian motion|Brownian motion]] itself, [[Ito's formula|Itô's formula]] for the change of variables, and [[The Fokker-Planck equation|the Fokker–Planck equation]] for the density. They are the vocabulary in which the continuous-time accounts of training and of generative modelling are written: the noise of stochastic gradient descent is modelled as a Brownian motion ([[SGD noise]]), a diffusion model is a stochastic differential equation whose reverse is another one ([[Diffusion models]]), and the density of the continuous-time limit of the iterates, and of the sample, solves a Fokker–Planck equation ([[kunin2024limiting]], Section 6; [[winther2026introduction]], Section 4).

The page is self-contained: it defines the path, states the formula and the equation, and works the smallest example that uses all three. It does not treat discretization, which is where a training run differs from the continuous-time limit; that is the subject of [[Stochastic differential equation approximations of SGD]].

## Definition

A Brownian motion is a random function of time fixed by its increments. Over an interval of length $h$ the increment is Gaussian with variance $h$, and increments over disjoint intervals are independent.

![[Standard Brownian motion]]

The definition does not ask for continuous paths. The source proves separately that a process with these finite-dimensional distributions exists whose trajectories are continuous, and that those trajectories are almost surely nowhere differentiable ([[berglund2021longtime]], Section 1.1). Continuity is what makes the path a curve; the absence of a derivative is what makes the calculus different from the ordinary one.

A diffusion is a process whose infinitesimal change is a drift in time plus a diffusion coefficient times the increment of a Brownian motion.

![[Ito diffusion]]

The equation separates the deterministic part from the random one: the drift $a$ is the instantaneous rate of change that the process would have without noise, and the diffusion coefficient $g$ says how strongly the noise enters and in which directions. The differential notation is shorthand; the source reads the equation as an integral equation and defines a strong solution as an adapted process that satisfies it almost surely, with both integrals finite almost surely ([[berglund2021longtime]], Section 1.2.3). The integral against $\mathrm{d}Z_t$ is the Itô integral, defined as a limit in $L^2$ of integrals of elementary adapted integrands ([[berglund2021longtime]], Section 1.2.1).

What a diffusion does to a density is the third object. The transition density $q_t(u, u')$ is the density of the state at time $t$ given that it started at $u$, and the marginal density averages it over the initial distribution.

![[Marginal density of a diffusion]]

The marginal density is the quantity that the Fokker–Planck equation determines. It exists when the transition density does, which the source assumes rather than proves ([[berglund2021longtime]], Section 1.3.4).

## Facts used in this wiki

**Itô's formula is the chain rule with one extra term.** For a smooth function of time and state, the differential has the ordinary two terms plus a second-order term in the diffusion coefficient. The extra term is not a correction of small size: it is of the same order as the drift term, because the square of a Brownian increment is of order $\mathrm{d}t$ rather than of order $\mathrm{d}t^2$.

![[Ito's formula]]

The smallest instance is the one that shows where the term comes from. With $h(t,u) = u^2$ and $\mathrm{d}u_t = \mathrm{d}Z_t$, the formula gives

$$\mathrm{d}(Z_t^2) = 2Z_t\,\mathrm{d}Z_t + \mathrm{d}t$$

([[berglund2021longtime]], Section 1.2.2, Eq. (1.2.20)). In ordinary calculus the second term would be absent and $Z_t^2$ would have differential $2Z_t\,\mathrm{d}Z_t$. The sum of the squared increments of a Brownian path over a partition converges to $t$, which the source proves as part of the proof of the formula ([[berglund2021longtime]], Section 1.2.2); this limit is the quadratic variation of the path, and it is why the second-order term survives.

**The Fokker–Planck equation is the density's equation of motion.** The drift transports the density and the diffusion spreads it.

![[The Fokker-Planck equation]]

The two terms have different characters. The first is a first-order derivative of the product of the drift and the density, and it moves probability mass without changing its total; the second is a second-order derivative of the diffusion matrix times the density, and it smooths the density out. When the diffusion coefficient vanishes, the second term is absent and the equation becomes the continuity equation of a deterministic flow ([[winther2026introduction]], Section 4). The equation is what lets a path description and a density description be used for the same process: the source derives from it that an ordinary differential equation and a stochastic one can have the same time-marginals, because a diffusion added to the drift can be cancelled by a change of the drift ([[winther2026introduction]], Section 4.1).

**A density that the adjoint kills does not move.** The stationary solutions of the Fokker–Planck equation are the densities that the adjoint of the generator annihilates.

![[A stationary density solves the stationary Fokker-Planck equation]]

> [!notation]
> - $\kappa$ — the inverse temperature constant of the isotropic Langevin equation: the constant in the stationary density $p \propto \mathrm{e}^{-\kappa V}$.

For the gradient diffusion $\mathrm{d}u_t = -\nabla V(u_t)\,\mathrm{d}t + \sqrt{2}\,\mathrm{d}Z_t$ with $V$ bounded below and $\int \mathrm{e}^{-V(u)}\,\mathrm{d}u < \infty$, the density proportional to $\exp(-V)$ is stationary ([[berglund2021longtime]], Section 2.1.1). It is the Gibbs distribution of the potential: the stationary solution of the isotropic, spatially independent Langevin equation is $p \propto \mathrm{e}^{-\kappa V}$, with $\kappa$ the inverse temperature constant ([[kunin2024limiting]], Section 6); for the gradient diffusion above, $\kappa = 1$. [[Langevin dynamics]] is the gradient diffusion, and this is the density it samples. The Ornstein–Uhlenbeck process is the special case of a quadratic potential, in which the stationary density is Gaussian.

## The smallest example

> [!notation]
> - $\mu$ — the growth rate of the linear diffusion: the drift of its logarithm per unit time, before the Itô correction.
> - $\gamma$ — the diffusion coefficient of the linear diffusion: the scale of its log-increment per unit time.

The smallest example that uses all three objects is the linear diffusion with multiplicative noise,

$$\mathrm{d}u_t = \mu\,u_t\,\mathrm{d}t + \gamma\,u_t\,\mathrm{d}Z_t$$

with constant growth rate $\mu$ and diffusion coefficient $\gamma$; the case $\mu = 0$ is what the source calls geometric Brownian motion. It is the model of a quantity whose growth rate is noisy, and it is solved by applying Itô's formula to the logarithm. With $h(u) = \log u$,

$$\mathrm{d}\log u_t = \frac{1}{u_t}\,\mathrm{d}u_t - \frac{1}{2u_t^2}\,(\mathrm{d}u_t)^2 = \Bigl(\mu - \frac{\gamma^2}{2}\Bigr)\mathrm{d}t + \gamma\,\mathrm{d}Z_t,$$

so that

$$u_t = u_0 \exp\Bigl( \Bigl(\mu - \frac{\gamma^2}{2}\Bigr)t + \gamma Z_t \Bigr)$$

([[berglund2021longtime]], Section 1.2.3, Eq. (1.2.50)). The factor $-\frac{1}{2}\gamma^2$ is the Itô correction: the ordinary chain rule would give $\mu t + \gamma Z_t$ in the exponent. The source states the solution for time-dependent coefficients and then specialises to $\mu = 0$ with constant $\gamma$ ([[berglund2021longtime]], Section 1.2.3).

The density of $u_t$ is the solution of the Fokker–Planck equation of this diffusion, and because the exponent is Gaussian the density is lognormal. The example therefore ties the three objects together: the SDE defines the path, Itô's formula solves it, and the Fokker–Planck equation gives the density of its state.

## Evidence and limits

The statements on this page are theorems of probability, not empirical findings. Each is proved in the source under the smoothness that it names: Itô's formula needs a function that is continuously differentiable in time and twice continuously differentiable in the state, and the Fokker–Planck equation needs a smooth transition density ([[berglund2021longtime]], Sections 1.2.2 and 1.3.4). Nothing on the page is measured, and no number on it comes from an experiment.

- **Smoothness is a real restriction.** Itô's formula is stated for a function that is continuously differentiable in time and twice continuously differentiable in the state, and the source's proof uses the second derivative throughout ([[berglund2021longtime]], Section 1.2.2). A function with fewer derivatives, such as $h(u) = |u|$, is outside the statement; the source does not treat that case, and neither does this page.
- **The density may not exist.** The Fokker–Planck equation is stated for a diffusion with a smooth transition density. A degenerate diffusion, whose noise does not act in every direction, may have no density with respect to Lebesgue measure, and then the equation is not available. The source states the equation under the hypothesis and does not prove when it holds ([[berglund2021longtime]], Section 1.3.4).
- **Continuous time is a limit.** The page describes a diffusion, not a discrete iteration. A training run updates in steps, and the SDE is a limit of the iteration as the step size goes to zero; when that limit is a good model of the iterates is a separate question, treated on [[Stochastic differential equation approximations of SGD]].
- **No statement here is about a network.** The theorems hold for every drift and diffusion coefficient that meet their smoothness conditions, whatever the data, the model or the algorithm. Each statement note therefore records that it is independent of every part of a learning setup, and the page names no model system or architecture.

## Where it is used

- [[Sampling guarantees for diffusion models]] is a theorem about the sampler of a diffusion model. Its proof compares the path measures of two diffusions with Girsanov's theorem, and the forward process it analyses is the Ornstein–Uhlenbeck process, whose stationary density is the Gaussian ([[chen2023sampling]], Sections 2.1 and 5.1).
- [[Diffusion models]] is the architecture page. The forward process, the reverse process and the probability-flow ODE are three differential equations with the same time-marginals, which is the consequence of the Fokker–Planck equation derived in Section 4.1 of [[winther2026introduction]]; the reverse drift contains the score of the marginal density.
- [[SGD noise]] describes the continuous-time account of stochastic gradient descent with momentum as an underdamped Langevin equation, and reads the stationary distribution and the probability current of that equation from its Fokker–Planck equation ([[kunin2024limiting]], Sections 4 to 6).
- [[Stochastic differential equation approximations of SGD]] is the framework page for replacing a discrete update by a stochastic differential equation, and for the conditions under which the replacement is valid.
- [[Langevin dynamics]] is the gradient diffusion and its Gibbs stationary density, the example of the corollary above.
- [[Gradient flow]] is the deterministic limit, in which the diffusion coefficient is zero and the Fokker–Planck equation becomes the continuity equation.
- [[Score matching]] is the estimation of the gradient of the log marginal density, the quantity that appears in the drift of the reverse process.
