---
type: paper
title: "Elucidating the Design Space of Diffusion-Based Generative Models"
authors: [Tero Karras, Miika Aittala, Timo Aila, Samuli Laine]
year: 2022
venue: "NeurIPS 2022"
arxiv: "2206.00364"
summary: A common framework of a noise schedule, a sampler and a preconditioned denoiser that unifies the diffusion model families, shows their design choices are largely independent, and reaches FID 1.79 on class-conditional CIFAR-10.
review: draft
---

## What it shows

- Expresses the VP, VE, iDDPM+DDIM and EDM model families in one framework: a noise schedule, a time-reparametrization, a denoiser and a sampler (Section 2, Table 1), and shows that the samplers of the three pre-trained models can be replaced by the framework's samplers with consistent or better FID at equal network evaluations (Figure 2).
- Shows that the probability flow ODE and a family of SDEs are related by a time-varying Langevin diffusion term: the SDEs of Song et al. are a sum of the probability flow ODE and a Langevin diffusion SDE with a deterministic noise-decay term and a noise-injection term whose noise contributions cancel, and the schedule $\beta(t)$ of the SDE expresses the relative rate at which existing noise is replaced with new noise (Section 4, Eq. 6).
- Proposes a deterministic sampler with Heun's second-order method and a noise-level schedule with a power exponent (Eq. 5) that it sets to 7 for its experiments, the exponent 3 being the one that nearly equalizes the truncation error per step (Section 3, Algorithm 3 and Eq. 5; Appendix D.1), and a stochastic sampler that alternates noise injection ("churn") with second-order ODE steps (Section 4, Algorithm 4).
- Proposes a preconditioning of the denoiser network with a noise-level-dependent skip connection (Eq. 7), derived by requiring unit-variance inputs and targets and minimal error amplification, which makes training robust (Section 5, Eq. 8; Table 2 config d).
- Proposes a loss weighting that equalizes the effective per-sample weights and a log-normal training distribution over noise levels that targets training to the intermediate noise levels where the loss can still be reduced (Section 5, Table 2 config e), which improves FID dramatically in all tested cases.
- Reports state-of-the-art FID of 1.79 for class-conditional CIFAR-10 and 1.97 unconditional with 35 network evaluations per image, and FID 1.36 for the ImageNet-64 model re-trained with the paper's improvements (Abstract).
- Reports that with its training setup on CIFAR-10, deterministic sampling is best and stochastic sampling is harmful, while on the more challenging ImageNet-64 stochastic sampling is clearly better, so that the optimal amount of stochasticity depends on the model (Section 5, Figure 5).
- Suspects that excessive stochasticity causes a gradual loss of detail and a drift toward oversaturated colors because practical denoisers induce a slightly non-conservative vector field (Section 4, Practical considerations).

> [!notation]
> - $\sigma_{\star}$ — the noise level of this paper: the standard deviation of the Gaussian noise added to the data; the source writes `$\sigma$`, `$\sigma_{\text{data}}$` and `$\sigma_{\text{max}}$` for the data and the maximum level.
> - $D_{\theta}$ — the denoiser network: trained to predict the clean signal from a noisy input at noise level $\sigma_{\star}$.
> - $F_{\theta}$ — the raw neural network layers from which $D_{\theta}$ is derived by the preconditioning of Eq. 7.
> - $S_{\text{churn}}$ — the amount of stochasticity of the stochastic sampler: the factor by which the noise level is increased before each ODE step.
> - $\beta(t)$ — the schedule of the SDE of Eq. (6): the coefficient of the deterministic noise-decay term, which expresses the relative rate at which existing noise is replaced with new noise. The source recovers the SDEs of Song et al. with $\beta(t) = \dot\sigma(t)/\sigma(t)$.

## Limits

The paper is an empirical design study: its central claim that the sampling, schedule and training choices are independent is tested on three pre-trained model families and on models trained from scratch on CIFAR-10 and ImageNet-64, not proved. The preconditioning and loss choices are derived from first principles but their final values are chosen empirically, and the optimal amount of stochasticity is found by grid search per model. The FID numbers are measured on $32\times 32$ CIFAR-10 and $64\times 64$ ImageNet; the paper says many of its parameter values may need re-adjustment for higher resolution. The claim that denoisers induce a non-conservative vector field is a suspicion ("We suspect that..."), not a measurement.