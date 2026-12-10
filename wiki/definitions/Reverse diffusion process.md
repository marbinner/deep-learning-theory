---
type: definition
kind: procedure
aliases: [Reverse process, Denoising chain, Reverse-time SDE]
summary: The learned Markov chain or stochastic differential equation that turns samples of the prior back into samples of the data, driven by the score of the marginal of the forward process.
axis: [data, architecture]
source: "[[song2021score]]"
locator: "Section 3.2, Eq. (6)"
review: draft
---

The **reverse diffusion process** of a [[Diffusion models|diffusion model]] runs the [[Forward diffusion process]] backwards: it starts from a draw of the prior and produces a draw of the data distribution. In its discrete form, as in [[ho2020denoising]], it is a Markov chain of learned Gaussian transitions,

$$r_\theta(u_{\tau-1} \mid u_\tau) = \mathcal{N}\bigl(u_{\tau-1}; \mu_\theta(u_\tau, \tau), C_\theta(u_\tau, \tau)\bigr), \qquad \tau = T, \dots, 1,$$

trained so that its marginals match those of the forward process; in [[ho2020denoising]] the mean is parameterized through a network $\varepsilon_\theta$ that predicts the noise added by the forward process, and the sampling step

$$u_{\tau-1} = \frac{1}{\sqrt{\alpha_\tau}}\Bigl(u_\tau - \frac{1-\alpha_\tau}{\sqrt{1-\bar\alpha_\tau}}\, \varepsilon_\theta(u_\tau, \tau)\Bigr) + \varsigma_{\tau} z, \qquad z \sim \mathcal{N}(0, I),$$

is called ancestral sampling. In its continuous form, as in [[song2021score]], the reverse of the forward SDE is itself an SDE running backwards in time,

$$\mathrm{d}u = \bigl[a(u, \tau) - g(\tau)^2 \nabla_u \log q_\tau(u)\bigr] \mathrm{d}\tau + g(\tau)\, \mathrm{d}\bar Z,$$

with $\bar Z$ a standard Wiener process when time flows from $T$ to $0$, and $q_\tau$ the density of the forward process at time $\tau$; the only learned part is the score $\nabla_u \log q_\tau$, estimated by a score network $\hat{s}(u, \tau)$ trained by [[Score matching]]. The reverse-time SDE of the VP forward SDE is the continuous limit of ancestral sampling, and the one of the VE forward SDE is the continuous limit of annealed Langevin dynamics ([[song2021score]], Sections 4.1 and 4.3).

> [!notation]
> - $r_\theta$ — the reverse process: its learned transition kernels $r_\theta(u_{\tau-1} \mid u_\tau)$.
> - $\mu_\theta$ — the mean of the reverse transition: the network that predicts $u_{\tau-1}$ from $u_\tau$ and $\tau$. The source writes `$\boldsymbol{\mu}_\theta$`.
> - $C_\theta$ — the covariance of the reverse transition; in [[ho2020denoising]] it is fixed to $\varsigma_{\tau}^2 I$ with $\varsigma_{\tau}^2$ either $\beta_\tau$ or $\tilde\beta_\tau$.
> - $\varepsilon_\theta$ — the noise-prediction network: predicts the noise that the forward process added, from $u_\tau$ and $\tau$. The source writes `$\boldsymbol{\epsilon}_\theta$`.
> - $\alpha_\tau$ — $1 - \beta_\tau$, with $\bar\alpha_\tau$ as in [[Forward diffusion process]].
> - $\varsigma_{\tau}$ — the standard deviation of the reverse transition at step $\tau$.
> - $z$ — the standard normal draw of one ancestral sampling step.
> - $\bar Z$ — the standard Wiener process of the reverse-time SDE, with time running from $T$ to $0$.
> - $\hat{s}$ — the score network: the neural network trained to approximate the score of the marginals of the forward process.
> - $\tilde\beta_\tau$ — the posterior variance of the forward process at step $\tau$, as in [[ho2020denoising]] (Eq. 7).

```quote
A remarkable result from Anderson (1982) states that the reverse of a diffusion process is also a diffusion process, running backwards in time and given by the reverse-time SDE: [...] where $\bar{\mathbf{w}}$ is a standard Wiener process when time flows backwards from $T$ to $0$, and $\mathrm{d}t$ is an infinitesimal negative timestep. Once the score of each marginal distribution, $\nabla_{\mathbf{x}}\log p_{t}(\mathbf{x})$, is known for all $t$, we can derive the reverse diffusion process from Eq. 6 and simulate it to sample from $p_{0}$.
```

## Remarks

- The source writes the state as `$\mathbf{x}$`, the data distribution as `$p_{0}$` and the marginal as `$p_{t}$`, the reverse transition as `$p_{\boldsymbol{\theta}}$` and its mean and covariance as `$\boldsymbol{\mu}_\theta$` and `$\boldsymbol{\Sigma}_\theta$`; here they are $u$, $q_\tau$, $r_\theta$, $\mu_\theta$ and $C_\theta$ as in [[Forward diffusion process]]. The source's reverse SDE is Eq. (6) of [[song2021score]], and its derivation is Anderson's time-reversal result (1982), not a result of the paper.
- In [[ho2020denoising]] the reverse process is trained on a weighted variational bound, whose simplified form $L_{\text{simple}}$ is an unweighted mean squared error on the predicted noise; the connection to [[Score matching]] is that this objective is a denoising score matching objective over multiple noise scales (Section 3.2 of the source).
- The reverse process is where the learned model of a diffusion model lives: the forward process is fixed, and every statement about what the model computes is a statement about the reverse process and the score it is driven by.
- The reverse process can be simulated stochastically (ancestral sampling, reverse diffusion samplers, predictor-corrector samplers) or deterministically through the [[Probability flow ODE]], which has the same marginals as the reverse-time SDE ([[song2021score]], Section 4.3).