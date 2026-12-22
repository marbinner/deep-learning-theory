---
type: architecture
summary: "Theory specific to latent-variable models that turn noise into data by learning to denoise at every noise level."
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> A diffusion model — a latent-variable model with a fixed Gaussian forward process that turns data into noise and a learned reverse process that turns noise back into data — is built from one learned object, the [[Denoiser|denoiser]]: the optimal denoiser at a noise level gives, scaled by the noise variance, the [[Score (definition)|score]] of the data perturbed by Gaussian noise of that level ([[karras2022elucidating]], Section 2). Sampling is the integration of a reverse-time stochastic differential equation or of the deterministic [[Probability flow ODE|probability flow ODE]] with the same marginals ([[song2021score]], Section 4).

The **diffusion model** is the architecture of the generative models that reach the lowest FID on class-conditional image synthesis today: the score-based models of [[song2019generative]] and [[song2021score]], the denoising diffusion probabilistic models of [[ho2020denoising]], and the framework of [[karras2022elucidating]] that unifies them. Its structure is a latent variable $u$ that follows a fixed Gaussian [[Forward diffusion process]] from the data to a tractable prior, and a learned [[Reverse diffusion process]] that turns a draw of the prior back into data by following the scores of the forward marginals at every noise level. The three parameterizations of the learned object — the [[Denoiser|denoiser]], the noise predictor and the score network — are interchangeable up to the schedule ([[karras2022elucidating]], Section 2), and the choice matters mainly for training robustness, not for what the model can express. This page collects what is known about the architecture itself: what it is, what its structure assumes, and the theory that is specific to it. The theory that holds for any generative model — the generalization bounds, the memorization thresholds — is stated on its own pages and linked from here.

## Definition

A diffusion model is specified by three choices, none of which mentions the data: the [[Forward diffusion process]], a Markov process $\{u_\tau : \tau \in [0, T]\}$ that turns data into a tractable prior; the learned [[Reverse diffusion process]] that turns a draw of the prior back into data; and the [[Denoiser|denoiser]] network that the reverse process evaluates at every noise level.

The **forward diffusion process** is either a discrete Markov chain of Gaussian perturbations with a variance schedule, as in [[ho2020denoising]],

$$q(u_\tau \mid u_{\tau-1}) = \mathcal{N}\bigl(u_\tau; \sqrt{1-\beta_\tau}\, u_{\tau-1}, \beta_\tau I\bigr), \qquad \tau = 1, \dots, T,$$

or the solution of an Itô stochastic differential equation, as in [[song2021score]],

$$\mathrm{d}u = a(u, \tau)\, \mathrm{d}\tau + g(\tau)\, \mathrm{d}Z,$$

with a drift coefficient $a$, a scalar diffusion coefficient $g$ that does not depend on $u$, and a standard Wiener process $Z$. The chain of [[ho2020denoising]] converges to the variance-preserving (VP) SDE $\mathrm{d}u = -\frac{1}{2}\beta(\tau)\, u\, \mathrm{d}\tau + \sqrt{\beta(\tau)}\, \mathrm{d}Z$, and the chain of [[song2019generative]] to the variance-exploding (VE) SDE $\mathrm{d}u = \sqrt{\mathrm{d}[v_{\mathrm{VE}}^2(\tau)]/\mathrm{d}\tau}\, \mathrm{d}Z$, where $v_{\mathrm{VE}}(\tau)$ is its noise schedule ([[song2021score]], Section 3.4). The marginal $q_\tau$ of $u_\tau$ is available in closed form from $u_0$ when the drift is affine, as for the VP and VE SDEs.

The **reverse diffusion process** is the time-reversal of the forward process. In its continuous form it is the reverse-time SDE

$$\mathrm{d}u = \bigl[a(u, \tau) - g(\tau)^2 \nabla_u \log q_\tau(u)\bigr] \mathrm{d}\tau + g(\tau)\, \mathrm{d}\bar{Z},$$

where $\bar{Z}$ is a standard Wiener process running backwards in time and $q_\tau$ is the marginal of the forward process at time $\tau$ ([[song2021score]], Section 4.1). In its discrete form it is a Gaussian chain with learned mean and covariance, as in [[ho2020denoising]],

$$u_{\tau-1} = \frac{1}{\sqrt{\alpha_\tau}}\Bigl(u_\tau - \frac{1-\alpha_\tau}{\sqrt{1-\bar\alpha_\tau}}\, \varepsilon_\theta(u_\tau, \tau)\Bigr) + \varsigma_{\tau} z, \qquad z \sim \mathcal{N}(0, I),$$

where $\varepsilon_\theta$ is the noise-prediction network and $\varsigma_\tau$ is the standard deviation of the reverse transition at step $\tau$.

The **probability flow ODE** is the deterministic process

$$\mathrm{d}u = \Bigl[a(u, \tau) - \tfrac{1}{2} g(\tau)^2 \nabla_u \log q_\tau(u)\Bigr] \mathrm{d}\tau,$$

whose trajectories share the same marginal densities $\{q_\tau : \tau \in [0, T]\}$ as the forward SDE ([[song2021score]], Section 4.3). It is determined by the SDE once the scores $\nabla_u \log q_\tau(u)$ are known for all $\tau$ and all $u$; when the score is approximated by a neural network $\hat{s}(u, \tau)$, it is a neural ordinary differential equation. Reversing it from a draw of the prior to $\tau = 0$ is a deterministic sampler of the model.

The **denoiser** at noise level $\sigma_\star$ is the function $D(u; \sigma_\star)$ that minimizes the expected squared error between its output and the clean signal over clean signals $v$ drawn from the data distribution and Gaussian noise $\xi$ of standard deviation $\sigma_\star$ ([[karras2022elucidating]], Section 2). The score of the noise-perturbed data distribution is the difference between the denoiser's output and its input, scaled by the noise variance,

$$\nabla_u \log q(u; \sigma_\star) = \bigl(D(u; \sigma_\star) - u\bigr) / \sigma_\star^2 .$$

The three parameterizations of the learned object — the denoiser, the noise predictor and the score network — are related by the preconditioning functions of [[karras2022elucidating]] (Eq. 11) and are interchangeable up to the schedule; the choice matters mainly for training robustness, not for what the model can express.

## What its structure assumes

**The forward process is fixed and known.** The forward diffusion process is not learned: it is a fixed Gaussian perturbation with a chosen variance schedule or noise schedule, and its marginals $q_\tau$ are available in closed form when the drift is affine, as for the VP and VE SDEs ([[song2021score]], Section 3.4). This is what makes the reverse process tractable: the transition kernel $q(u_\tau \mid u_0)$ is a Gaussian whose mean and variance are known, so the denoising score matching objective of [[song2019generative]] (Eq. 2) and the continuous objective of [[song2021score]] (Eq. 7) are both integrals of a known Gaussian against the data. The architecture assumes nothing about the data distribution beyond that it has a density: the forward process turns any data distribution into a tractable prior, and the reverse process learns to turn it back.

**The learned object is a denoiser or a score network.** The architecture assumes that the reverse process can be specified by a neural network that predicts either the clean signal from a noisy input (the denoiser), the noise added to the input (the noise predictor), or the score of the noise-perturbed data distribution (the score network). These three are interchangeable up to the schedule ([[karras2022elucidating]], Section 2), and the choice matters mainly for training robustness. The architecture does not assume anything about the network beyond that it can approximate the denoiser or the score at every noise level; the theorems below are stated for the optimal denoiser or the optimal score, not for a trained one.

**The reverse process is a time-reversal of the forward process.** The reverse diffusion process is not an arbitrary generative model: it is the time-reversal of the forward process, and its drift is determined by the scores of the forward marginals ([[song2021score]], Section 4.1). This is what connects the architecture to the theory of stochastic differential equations: the reverse-time SDE is a known object, and the samplers are discretizations of it. The architecture assumes that the forward process is Markov and that its time-reversal exists, which holds for the Gaussian perturbations of the VP and VE SDEs.

**Sampling is the integration of a stochastic or deterministic process.** The samplers of the architecture are numerical methods for the reverse-time SDE or for the probability flow ODE, not separate algorithms. The ancestral sampling of [[ho2020denoising]] is one discretization of the reverse-time VP SDE, and the reverse diffusion samplers of [[song2021score]] discretize the reverse-time SDE in the same way as the forward one for any forward discretization (Section 4.2 and Appendix E). The deterministic samplers of [[karras2022elucidating]] discretize the probability flow ODE. The architecture assumes that the discretization converges to the continuous process as the step size goes to zero; no result here bounds the sampling error of a given discretization.

## Theory specific to it

**The optimal denoiser gives the score of the noise-perturbed data.** The identity that connects the denoiser to the score is the foundation of the architecture:

![[The optimal denoiser gives the score of the noise-perturbed data]]

The identity holds at every noise level and for every data distribution: it is an algebraic consequence of the form of the Gaussian perturbation, and it does not depend on the architecture of the denoiser, on the initialization or on the sampling algorithm. It is the reason a denoiser trained at every noise level gives the score of every marginal of the forward process, and the reason the three parameterizations of the learned object are interchangeable. The identity says what the optimal denoiser gives, not what a trained one gives: a denoiser trained on a finite sample and a finite number of steps approximates the right-hand side, and the gap is the subject of the planned page [[Sampling guarantees for diffusion models]].

**Score matching identifies the score of the diffusion marginals.** The training objective of the architecture is the denoising score matching objective of [[song2019generative]] (Eq. 2) or the continuous objective of [[song2021score]] (Eq. 7), and the identification of its optimum is the reason the trained network gives the score of the forward marginals:

![[Score matching identifies the score of the diffusion marginals]]

The statement is conditional on sufficient data and capacity: it is the population-level identification of the optimum, not a finite-sample or finite-capacity guarantee. The paper gives no rate and no theorem beyond the cited consistency of score matching; the condition is the same as for score matching in general ([[song2019generative]], Section 2). What the trained network gives at a finite sample is the subject of the planned page [[Sampling guarantees for diffusion models]].

**Ancestral sampling is one discretization of the reverse-time SDE.** The samplers of the architecture are discretizations of the reverse-time SDE, and the ancestral sampling of [[ho2020denoising]] is one special case:

![[Ancestral sampling is one discretization of the reverse-time SDE]]

The result is a statement about the relationship between discretizations of the same continuous process, not a bound on the sampling error: any discretization converges to the reverse-time SDE as the step size goes to zero, and the choice of discretization changes the constants, not the limit. The paper gives no theorem about the rate of convergence of a given discretization.

**What the sources measure.** The empirical results of the architecture are measured on image synthesis. [[ho2020denoising]] report FID 3.17 on CIFAR-10. [[song2021score]] report 2.99 bits/dim on uniformly dequantized CIFAR-10 by the instantaneous change of variables formula for the probability flow ODE (Table 2). [[karras2022elucidating]] report state-of-the-art FID of 1.79 for class-conditional CIFAR-10 and 1.97 unconditional with 35 network evaluations per image, and FID 1.36 for class-conditional ImageNet-64 (Section 5, Table 2; Section 3). [[karras2022elucidating]] report that with its training setup on CIFAR-10, deterministic sampling is best and stochastic sampling is harmful, while on the more challenging ImageNet-64 stochastic sampling is clearly better, so that the optimal amount of stochasticity depends on the model (Section 5, Figure 5). They also report that excessive stochasticity causes a gradual loss of detail and a drift toward oversaturated colors, which they attribute to denoisers inducing a slightly non-conservative vector field (Section 4, Practical considerations).

**What the architecture does not do.** The architecture has no built-in invariance beyond the Gaussian perturbation of the forward process. The theorems above say nothing about which data distribution the trained network prefers: they compare what the optimal denoiser or the optimal score gives at unlimited capacity. And the empirical results above are measured at the scales and data sets of the cited papers; no result here says how the architecture behaves at a scale none of them tried. The generalization and memorization of the architecture are the subjects of the planned pages [[Generalization and memorization in diffusion models]] and [[Why diffusion models generalize]].

## Open questions

The questions below are open for the diffusion model, as stated by the sources that raise them.

- **What does a trained denoiser give at a finite sample?** The theorems above identify the optimum of the training objective; the gap between the trained network and the optimum is the subject of the planned page [[Sampling guarantees for diffusion models]]. [[karras2022elucidating]] report that the preconditioning and the loss weighting matter for what the model learns in practice (Section 5), but give no theorem about the finite-sample error. For the best linear denoiser of a finite training set the error is calculated: on average the training set [[A finite training set acts on the optimal linear denoiser like a larger noise level|acts like a larger noise level]] ([[wang2026random]]).
- **Which SDE in the family is best to sample from?** [[karras2022elucidating]] report that the optimal amount of stochasticity depends on the model (Section 5, Figure 5), and attribute the loss of detail under excessive stochasticity to denoisers inducing a slightly non-conservative vector field (Section 4); no result here says which SDE is best for a given model or data distribution.
- **Why do diffusion models generalize?** The architecture reaches low FID on image synthesis, but the reason it generalizes to unseen data is the open question [[Why diffusion models generalize]] states; the planned page [[Generalization and memorization in diffusion models]] collects what is known about when a diffusion model reproduces its training set and when it generates new samples. Part of the answer is an order in time: a U-Net [[A U-Net denoiser fits real images no better than Gaussian samples for its first thousand steps|first uses only the mean and the covariance of its images]] ([[bardone2026theory]]), and in the lazy regime [[A lazily trained denoiser learns the covariance of the data before the noise of its training copies by a factor n over d|the modes that carry the training noises are learned later by a factor of order $n/d$]] ([[urfin2026first]]).
- **What is the rate of convergence of a given discretization?** The samplers of the architecture are discretizations of the reverse-time SDE or the probability flow ODE, and any discretization converges as the step size goes to zero, but the sources give no theorem about the rate of convergence of a given discretization. The planned page [[Sampling guarantees for diffusion models]] is the subject that would answer this.