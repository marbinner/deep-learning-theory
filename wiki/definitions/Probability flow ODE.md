---
type: definition
kind: procedure
aliases: [Probability flow, Deterministic sampler]
summary: The ordinary differential equation whose trajectories share the marginal densities of a diffusion process, obtained by subtracting half the score term from the drift of the forward SDE.
axis: [data, architecture]
source: "[[song2021score]]"
locator: "Section 4.3, Eq. (13)"
review: draft
---

The **probability flow ODE** of a [[Diffusion models|diffusion model]] is the deterministic process

$$\mathrm{d}u = \Bigl[a(u, \tau) - \tfrac{1}{2} g(\tau)^2 \nabla_u \log q_\tau(u)\Bigr] \mathrm{d}\tau,$$

whose trajectories share the same marginal densities $\{q_\tau : \tau \in [0, T]\}$ as the [[Forward diffusion process]] SDE $\mathrm{d}u = a(u, \tau)\, \mathrm{d}\tau + g(\tau)\, \mathrm{d}Z$, with $a$, $g$, $Z$ and $q_\tau$ as in [[Forward diffusion process]]. It is determined by the SDE once the scores $\nabla_u \log q_\tau(u)$ are known for all $\tau$ and all $u$; when the score is approximated by a neural network $\hat{s}(u, \tau)$, it is a neural ordinary differential equation. Reversing it from a draw of the prior to $\tau = 0$ is a deterministic sampler of the model: it turns noise into data with no randomness beyond the initial draw ([[song2021score]], Section 4.3).

> [!notation]
> - $q_\tau$ — the density whose score is taken: the data distribution, a noise-perturbed data distribution, the marginal of the forward diffusion process at a diffusion time, or the forward process and its transition kernels.
> - $\hat{s}$ — the score network: the neural network trained to approximate the score of the marginals of the forward process.
> - $\zeta$ — the integration variable of the substitution of the variance-exploding noise schedule with the drift of the variance-preserving SDE, a time variable in $[0, T]$.

```quote
For all diffusion processes, there exists a corresponding deterministic process whose trajectories share the same marginal probability densities $\{p_{t}(\mathbf{x})\}_{t=0}^{T}$ as the SDE. This deterministic process satisfies an ODE (more details in Section D.1): [...] which can be determined from the SDE once scores are known. We name the ODE in Eq. 13 the probability flow ODE.
```

## Remarks

- The source writes the state as `$\mathbf{x}$`, the marginals as `$\{p_{t}(\mathbf{x})\}_{t=0}^{T}$` and the drift as `$\mathbf{f}$`; here they are $u$, $\{q_\tau\}$ and $a$ as in [[Forward diffusion process]]. The derivation is in Appendix D.1 of the source, under its own regularity assumptions; the paper states no theorem about the ODE.
- Because the ODE is deterministic and invertible, it gives an exact change of variables: the likelihood of a datapoint is computed by the instantaneous change of variables formula, which is how [[song2021score]] reach 2.99 bits/dim on uniformly dequantized CIFAR-10 (Table 2). The same invertibility makes the encoding of a datapoint by the ODE uniquely identifiable when the forward SDE has no trainable parameters ([[song2021score]], Section 5).
- [[karras2022elucidating]] write the same ODE in their own symbols as $\mathrm{d}u = -\dot\sigma(\tau)\, \sigma(\tau)\, \nabla_u \log q(u; \sigma(\tau))\, \mathrm{d}\tau$ (Eq. 1), with $\sigma(\tau)$ a noise schedule and $q(u; \sigma)$ the data convolved with Gaussian noise of standard deviation $\sigma$; the two forms are the same ODE under the substitution $\sigma(\tau)^2 = \int_0^\tau g(\zeta)^2\, \mathrm{d}\zeta$ against the drift of the VP SDE.
- The ODE and the reverse-time SDE have the same marginals but different trajectories: stochastic samplers correct errors made in earlier steps through their noise injection, deterministic ones do not, and which is better depends on the model ([[karras2022elucidating]], Section 4 and Figure 5).