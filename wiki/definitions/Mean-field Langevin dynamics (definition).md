---
type: definition
kind: procedure
axis: algorithm
summary: Noisy gradient descent on the distribution of the parameters of a wide network, a stochastic differential equation whose drift is the gradient of the risk in the distribution and whose noise strength sets the entropy regularization.
source: "[[nitanda2022convex]]"
locator: "Eqs. (7) and (8)"
review: draft
---

The **mean-field Langevin dynamics** is the stochastic differential equation

$$\mathrm{d}\theta_t = -\nabla \frac{\delta F}{\delta q}(q_t)(\theta_t)\,\mathrm{d}t + \sqrt{2\lambda}\,\mathrm{d}W_t, \qquad \theta_t \sim q_t,$$

where $q_t$ is the density of the parameters at time $t$, $F$ is the convex risk of the mean-field network as a functional of the density, $\frac{\delta F}{\delta q}$ is its functional derivative, and $W_t$ is a standard Brownian motion. The density $q_t$ solves the nonlinear Fokker–Planck equation

$$\frac{\partial q_t}{\partial t} = \nabla\cdot\Bigl(q_t\,\nabla \frac{\delta F}{\delta q}(q_t)\Bigr) + \lambda\,\nabla^2 q_t ,$$

which is a [[Wasserstein gradient flow]] of the entropy-regularized objective $F(q) + \lambda\,\mathbb{E}_q[\log q]$. The dynamics is noisy gradient descent on the distribution of the parameters: the noise of strength $\sqrt{2\lambda}$ turns the gradient flow of the risk into the gradient flow of the risk plus an entropy term. Its discretization with step size $\eta$ is

$$\theta^{(k+1)} = \theta^{(k)} - \eta\,\nabla \frac{\delta F}{\delta q}(q^{(k)})(\theta^{(k)}) + \sqrt{2\lambda\eta}\,\xi^{(k)}, \qquad \xi^{(k)} \sim \mathcal{N}(0, I_d),$$

which is noisy gradient descent on the parameters of the network, each step moving with the gradient of the risk evaluated at the current distribution of the parameters.

> [!notation]
> - $F$ — the convex risk of the mean-field network as a functional of the density; the source writes the risk as `F`.
> - $\delta$ — the variation of the risk with respect to the density: $\delta F/\delta q$ is the functional derivative of the risk $F$ at the density $q$, a function of the density and of the parameter; the source writes it `\delta F/\delta q`.
> - $\xi$ — the standard Gaussian noise added at a step of the discretized dynamics; $\xi^{(k)}$ at step $k$.

The wiki's symbols are kept as they are: $\lambda$ is the penalty strength, and here the noise of strength $\sqrt{2\lambda}$ plays the role of the entropy penalty; $\eta$ is the learning rate, and here the step size of the discretized dynamics; $W$ is a weight matrix, and the Brownian motion is written $W_t$ with a subscript, as in the source.

```quote
To solve the problem (4), we consider the following (continuous-time) mean field Langevin dynamics:

$$\mathrm{d}\theta_{t}=-\nabla\frac{\delta F}{\delta q}(q_{t})(\theta_{t})\mathrm{d}t+\sqrt{2\lambda}\mathrm{d}W_{t},$$

(7)

where $\theta_{t}\sim q_{t}(\theta)\mathrm{d}\theta$ and $\{W_{t}\}_{t\geq 0}$ is the Brownian motion in $\mathbb{R}^{d}$ with $W_{0}=0$. Here, the gradient $\nabla$ of the functional derivative $\frac{\delta F(q)}{\delta q}(\theta)$ is applied with respect to $\theta$. It is known that the distribution of $\theta_{t}$ following the dynamics (7) solves nonlinear Fokker–Planck equation:

$$\frac{\partial q_{t}}{\partial t}=\nabla\cdot\left(q_{t}\nabla\frac{\delta F}{\delta q}(q_{t})\right)+\lambda\Delta q_{t}. $$

(8)
```

## Remarks

- The dynamics reduces to the [[Overdamped Langevin diffusion|overdamped Langevin diffusion]] when $F$ is linear in the density, that is, when the risk of the network is linear in the distribution of its parameters ([[suzuki2023convergence]], Section 2); the nonlinearity of the two-layer risk is what makes the Fokker–Planck equation nonlinear and its analysis harder ([[nitanda2022convex]], Section 1.2).
- The discrete update is the mean-field limit of noisy gradient descent on the parameters of a two-layer network: the mean-field limit of the per-neuron gradient step is the drift here, and the noise is the same Gaussian the finite-width SGD carries ([[nitanda2022convex]], Section 2.3).
- The source writes the density as `q` and the parameter as `\theta`; this note keeps those, and writes the functional derivative as `\delta F/\delta q`. The wiki's $\lambda$ is the strength of a penalty; here it is the strength of the noise, which the source ties to the weight of the entropy term.