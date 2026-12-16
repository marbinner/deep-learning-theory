---
type: definition
kind: procedure
axis: algorithm
summary: A nonlinear Fokker–Planck or McKean–Vlasov dynamics in which each particle follows the gradient of the first variation of a measure-valued objective plus an optional reference drift, with Brownian noise at temperature tau.
source: "[[chizat2022mean]]"
locator: "Section 1, Eq. (5); Section 2.4, Eq. (11)"
review: draft
---

Let $G$ be a measure-valued objective with first variation $V[\rho]$, let $\tau>0$ be the temperature, and let $\nu$ be a reference measure with density $g\propto\mathrm{e}^{-U}$ (the Lebesgue measure, with $U\equiv0$, in the standard case). The **mean-field Langevin dynamics** (MFLD) of $G$ at temperature $\tau$ is the nonlinear Fokker–Planck equation for the law $\rho_t$ of a particle with parameter $\theta_t$ at time $t$,

$$\partial_t\rho_t=\nabla\cdot\bigl(\rho_t\nabla V[\rho_t]\bigr)+\tau\Delta\rho_t+\tau\nabla\cdot\bigl(\rho_t\nabla U\bigr),$$

or equivalently the McKean–Vlasov stochastic differential equation

$$\mathrm{d}\theta_t=-\bigl(\nabla V[\rho_t](\theta_t)+\tau\nabla U(\theta_t)\bigr)\,\mathrm{d}t+\sqrt{2\tau}\,\mathrm{d}\mathcal{W}_t,$$

started from a distribution $\rho_0$, where $\mathcal{W}_t$ is a standard Brownian motion in $\mathbb{R}^D$ and $\rho_t$ is the law of $\theta_t$. In the standard case $U\equiv0$ this is Chizat's Eq. (5) and Eq. (11). The law $\rho_t$ is the [[Wasserstein gradient flow]] of the [[Free energy of a measure-valued objective|free energy]].

> [!notation]
> - $\rho$ — the law of a particle as a probability distribution on $\mathbb{R}^D$; subscripts and superscripts denote time or iteration and starred superscripts denote optima.
> - $\hat\rho$ — the empirical distribution of finitely many particles.
> - $G$ — the measure-valued objective.
> - $V$ — the first variation of $G$ at a distribution.
> - $\tau$ — the temperature of the Brownian noise and the weight of the entropy.
> - $\nu$ — the reference measure of the entropy, with density $g$.
> - $g$ — the density of the reference measure; it is identically one for the Lebesgue reference.
> - $U$ — the potential when the reference density is proportional to $\mathrm{e}^{-U}$.
> - $\mathcal{W}$ — a standard Brownian motion in $\mathbb{R}^D$.
> - $D$ — the dimension of the parameter space of one particle.
> - $\Delta$ — the Laplacian in the parameter variable.
> - $\xi$ — a standard Gaussian noise vector in $\mathbb{R}^D$.
> - $\delta$ — the Dirac point mass at a parameter.

```quote
The dynamics obtained in the many-particle $m\to\infty$ and vanishing step-size $\eta\to 0$ limit was called the Mean-Field Langevin dynamics in Hu et al. [2021] and is our object of interest. In this limit, the distribution $\mu_{t}$ of particles at time $t=k\eta$ solves the following drift-diffusion partial differential equation (PDE) of McKean-Vlasov type:

$$\partial_{t}\mu_{t}=\nabla\cdot\big(\mu_{t}\nabla V[\mu_{t}]\big)+\tau\Delta\mu_{t}$$

(5)

where $\nabla\cdot$ stands for the divergence operator and $V[\mu]\in\mathcal{C}^{1}(\mathbb{R}^{d})$ is the first-variation of $G$ at $\mu$ (see Definition 2.1).
[...]
Given Eq. (10) standard results about mean-field systems tell us that as $m\to\infty$, the random measure $\hat{\mu}_{k}$ becomes deterministic, so that in the limit (and taking also the small-step size limit $\eta\to 0$) the particles trajectories are given by i.i.d. samples from the following stochastic differential equation (SDE)

$\displaystyle\left\{\begin{aligned} \mathrm{d}X_{t}&=-\nabla V[\mu_{t}](X_{t})\mathrm{d}t+\sqrt{2\tau}\mathrm{d}B_{t},\quad X_{0}\sim\mu_{0}\\
\mu_{t}&=\mathrm{Law}(X_{t})\end{aligned}\right.$

(11)

where $(B_{t})_{t\geq 0}$ is a Brownian motion.
```

## Remarks

- The source writes the distribution as `\mu_t`, the initial law as `\mu_0`, the particle variable as `X_t` and the Brownian motion as `B_t`; this note writes $\rho_t$, $\rho_0$, $\theta_t$ and $\mathcal{W}_t$, to agree with the wiki's notation for a distribution, a trainable parameter and a Brownian motion. The reference term $\tau\nabla\cdot(\rho_t\nabla U)$ is written out here because [[hu2021mean]] takes a general Gibbs reference weight; it is absent from Chizat's and Nitanda's equations, which use Lebesgue entropy.
- The $m$-particle Euler discretization of the SDE is the noisy particle gradient descent (NPGD) algorithm of [[chizat2022mean]] (Section 2.3, Eq. (10)): with independent initial particles $\theta_i^{(0)}\sim\rho_0$ and independent standard Gaussian vectors $\xi_i^{(k)}$, it updates
$$\theta_i^{(k+1)}=\theta_i^{(k)}-\eta\nabla V[\hat\rho_k](\theta_i^{(k)})+\sqrt{2\eta\tau}\,\xi_i^{(k)},\qquad \hat\rho_k=\frac{1}{m}\sum_{i=1}^m\delta_{\theta_i^{(k)}},$$
where $\eta$ is the learning rate and $m$ is the number of particles. In the one-particle distributional recursion of [[nitanda2022convex]] (Section 2.2, Eq. (10)), the same update uses the law $\rho^{(k)}$ of the particle in place of the empirical distribution $\hat\rho_k$. When $G$ is linear in the distribution, the particles are independent and each follows the [[Unadjusted Langevin algorithm]].
- The definition is a procedure in the sense of the wiki: it fixes the dynamics once $G$, the temperature and the reference measure are chosen. It is not itself a statement about convergence; the results on this page give conditions under which the law reaches the free-energy minimizer.
