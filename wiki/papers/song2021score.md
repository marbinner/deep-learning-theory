---
type: paper
title: "Score-Based Generative Modeling through Stochastic Differential Equations"
authors: [Yang Song, Jascha Sohl-Dickstein, Diederik P. Kingma, Abhishek Kumar, Stefano Ermon, Ben Poole]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2011.13456"
summary: Unifies score-based generative modeling and diffusion probabilistic models as one Itô stochastic differential equation from data to a tractable prior, with a reverse-time SDE for sampling and a probability flow ODE with the same marginals.
review: draft
---

## What it shows

- Defines the forward diffusion as an Itô stochastic differential equation with a state-dependent drift, a scalar diffusion coefficient that does not depend on the state, and a standard Wiener process (Eq. 5, Section 3.1), and the reverse-time SDE obtained from Anderson's time-reversal result, which adds a score term to the drift (Eq. 6, Section 3.2).
- Gives the continuous denoising score matching objective (Eq. 7, Section 3.3) for a time-dependent score model, with the statement that with sufficient data and model capacity its optimal solution equals the score of the marginals of the forward process almost surely (Section 3.3).
- Shows that the SMLD perturbation chain converges to the Variance Exploding (VE) SDE (Eq. 9) and the DDPM chain to the Variance Preserving (VP) SDE (Eq. 11), and proposes the sub-VP SDE (Eq. 12), whose variance is bounded by the VP SDE's at every intermediate time (Section 3.4, Appendix B).
- Shows that ancestral sampling, the sampling method of DDPM, is one special discretization of the reverse-time VP SDE (Section 4.1, Appendix E), and proposes reverse diffusion samplers that discretize the reverse-time SDE the same way as the forward one.
- Derives the probability flow ODE (Eq. 13, Section 4.3), whose trajectories share the same marginal densities as the forward SDE with half the score term subtracted from its drift, and uses it for exact likelihood computation via the instantaneous change of variables formula, reaching 2.99 bits/dim on uniformly dequantized CIFAR-10 (Table 2).
- Proposes predictor-corrector (PC) samplers (Section 4.2, Appendix G): a numerical SDE solver as the predictor, score-based MCMC as the corrector; they generalize the samplers of SMLD (annealed Langevin as corrector) and DDPM (ancestral sampling as predictor) and improve sample quality at equal computation (Table 1).
- Reports new records for unconditional CIFAR-10 generation at the time — an inception score of 9.89 and FID of 2.20 with the deep VE model NCSN++ cont., the first high-fidelity $1024\times 1024$ samples from a score-based model (Section 4.4, Tables 2 and 3) — and states that VE SDEs typically give better sample quality and VP/sub-VP SDEs better likelihoods.
- Notes that the forward SDE has no trainable parameters and that its probability flow ODE gives the same trajectories given perfectly estimated scores, so the encoding of a datapoint is uniquely identifiable (Section 5).

> [!notation]
> - $q_{\mathrm{src}}$ — the marginal density of the forward process at time $t$; the source writes `p_t`.
> - $s_{\mathrm{src}}$ — the time-dependent score network of the source, written `s_theta`, as in [[song2019generative]].
> - $\beta_{\mathrm{rate}}$ — the noise-rate function of the VP and sub-VP SDEs; the source writes `beta(t)` and, for the discrete chain, `beta_i`.
> - $\sigma_{\star}$ — the noise levels of the SMLD chain; the source writes `sigma_i`, as in [[song2019generative]].

## Limits

The framework has no theorem of its own: the time-reversal result is Anderson's (1982), the consistency of score matching is cited from Hyvärinen (2005) and Song & Ermon (2019), and the statements about the marginals of the probability flow ODE are derivations in Appendices B and D under the paper's own regularity assumptions. The comparison of samplers is measured on CIFAR-10 at $32\times 32$ with fixed architectures; the FID of 2.20 and the likelihood of 2.99 bits/dim come from different models (deep VE for quality, deep sub-VP for likelihood) and different samplers. The paper does not report how the quality depends on the amount of training data, and the "uniquely identifiable encoding" claim is empirical (Section D.5).