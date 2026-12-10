---
type: definition
kind: procedure
aliases: [Forward process, Diffusion process, Noising process]
summary: A Markov process that turns data into a tractable noise distribution, either as a discrete chain of Gaussian perturbations with a variance schedule or as the solution of an Itô stochastic differential equation.
axis: [data, architecture]
source: "[[song2021score]]"
locator: "Section 3.1, Eq. (5)"
review: draft
---

The **forward diffusion process** of a [[Diffusion models|diffusion model]] is a process $\{u_\tau : \tau \in [0, T]\}$ that starts at the data distribution and ends at a tractable prior. In its discrete form, as in [[ho2020denoising]], it is a Markov chain that adds Gaussian noise to the data step by step according to a variance schedule $\beta_1, \dots, \beta_T$:

$$q(u_\tau \mid u_{\tau-1}) = \mathcal{N}\bigl(u_\tau; \sqrt{1-\beta_\tau}\, u_{\tau-1}, \beta_\tau I\bigr), \qquad \tau = 1, \dots, T,$$

so that $u_T$ is approximately distributed as $\mathcal{N}(0, I)$ and $u_\tau$ at any step is available in closed form from $u_0$,

$$q(u_\tau \mid u_0) = \mathcal{N}\bigl(u_\tau; \sqrt{\bar\alpha_\tau}\, u_0, (1-\bar\alpha_\tau) I\bigr), \qquad \bar\alpha_\tau = \prod_{j=1}^{\tau} (1-\beta_j).$$

In its continuous form, as in [[song2021score]], the same perturbation is the solution of the Itô stochastic differential equation

$$\mathrm{d}u = a(u, \tau)\, \mathrm{d}\tau + g(\tau)\, \mathrm{d}Z,$$

with a drift coefficient $a$, a scalar diffusion coefficient $g$ that does not depend on $u$, and a standard Wiener process $Z$. The chain of [[ho2020denoising]] converges to the variance-preserving (VP) SDE $\mathrm{d}u = -\frac{1}{2}\beta(\tau)\, u\, \mathrm{d}\tau + \sqrt{\beta(\tau)}\, \mathrm{d}Z$, and the chain of [[song2019generative]] to the variance-exploding (VE) SDE $\mathrm{d}u = \sqrt{\mathrm{d}[v_{\mathrm{VE}}^2(\tau)]/\mathrm{d}\tau}\, \mathrm{d}Z$, where $v_{\mathrm{VE}}(\tau)$ is its noise schedule ([[song2021score]], Section 3.4).

> [!notation]
> - $u_\tau$ — the state of the forward process at diffusion time $\tau$: a noisy version of the data. $u_0$ is a data point, $u_T$ the terminal noise. The source writes `$\mathbf{x}(t)$`; the wiki writes $t$ for training time, so this note uses $\tau$ for diffusion time.
> - $\tau$ — the diffusion time of the forward process, from $0$ to $T$. The source writes `$t$`.
> - $q$ — the density whose score is taken: the data distribution, a noise-perturbed data distribution, the marginal of the forward diffusion process at a diffusion time, or the forward process and its transition kernels.
> - $\beta_\tau$ — the variance schedule of the discrete forward chain: the variance of the Gaussian added at step $\tau$. The source writes `$\beta_i$` for the step $i$ of its chain.
> - $\bar\alpha_\tau$ — the product $\prod_{j=1}^{\tau} (1-\beta_j)$: the signal retained after $\tau$ steps.
> - $a$ — the drift coefficient of the forward SDE: a vector-valued function of the state and time. The source writes `$\mathbf{f}$`.
> - $g$ — the diffusion coefficient of the forward SDE: a scalar function of time.
> - $Z$ — the standard Wiener process that drives the forward SDE.
> - $v_{\mathrm{VE}}$ — the noise schedule of the VE SDE: the standard deviation of the noise added by time $\tau$.
> - $T$ — the terminal time of the forward process: the time at which the process reaches the prior.

```quote
Our goal is to construct a diffusion process $\{\mathbf{x}(t)\}_{t=0}^{T}$ indexed by a continuous time variable $t\in[0,T]$, such that $\mathbf{x}(0)\sim p_{0}$, for which we have a dataset of i.i.d. samples, and $\mathbf{x}(T)\sim p_{T}$, for which we have a tractable form to generate samples efficiently. [...] This diffusion process can be modeled as the solution to an Itô SDE: [...] where $\mathbf{w}$ is the standard Wiener process (a.k.a., Brownian motion), $\mathbf{f}(\cdot,t):\mathbb{R}^{d}\to\mathbb{R}^{d}$ is a vector-valued function called the drift coefficient of $\mathbf{x}(t)$, and ${g}(\cdot):\mathbb{R}\to\mathbb{R}$ is a scalar function known as the diffusion coefficient of $\mathbf{x}(t)$.
```

## Remarks

- The source writes the state as `$\mathbf{x}(t)$`, the data distribution as `$p_{0}$`, the prior as `$p_{T}$`, the marginal density of $u_\tau$ as `$p_{t}$`, the transition kernel from $u(\sigma)$ to $u(t)$ as `$p_{0t}$` and the drift as `$\mathbf{f}$`; here the state is $u_\tau$, the marginals $q_\tau$, and the drift $a$. The source assumes the diffusion coefficient is scalar and independent of the state for ease of presentation, and says its theory generalizes to matrix-valued, state-dependent coefficients (Appendix A).
- The forward process has no trainable parameters: its drift and diffusion are prescribed, and the only learned part of a diffusion model is the reverse process ([[Reverse diffusion process]]). This is what makes the encoding of a datapoint by the [[Probability flow ODE]] uniquely identifiable ([[song2021score]], Section 5).
- The two discrete chains of [[ho2020denoising]] ($\beta_\tau$ from $10^{-4}$ to $0.02$, $T = 1000$) and [[song2019generative]] ($L = 10$ noise levels, geometric from $1$ to $0.01$) are the two SDEs above at finite resolution; the choice of schedule is a design choice, not a consequence of the framework ([[karras2022elucidating]], Section 2).
- The sub-VP SDE of [[song2021score]] (Eq. 12) is a third member of the family, whose variance is bounded by the VP SDE's at every intermediate time; its likelihoods on CIFAR-10 are the best of the three.