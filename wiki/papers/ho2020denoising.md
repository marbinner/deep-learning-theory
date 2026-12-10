---
type: paper
title: "Denoising Diffusion Probabilistic Models"
authors: [Jonathan Ho, Ajay Jain, Pieter Abbeel]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.11239"
summary: A latent-variable model with a fixed Gaussian forward noising process and a learned Gaussian reverse chain trained on a weighted variational bound whose simplified form is a mean squared error on the predicted noise; FID 3.17 on CIFAR-10.
review: draft
---

## What it shows

- Defines the diffusion model as a latent variable model with learned Gaussian transitions in the reverse chain and a fixed forward chain that adds Gaussian noise with a variance schedule (Section 2, Eqs. 1 and 2), trained on the variational bound (Eq. 3) decomposed into per-step KL terms (Eq. 5).
- Derives the connection between the noise-prediction parameterization of the reverse mean and denoising score matching (Section 3.2): the bound term becomes a weighted mean squared error on the predicted noise (Eq. 12), and "the complete sampling procedure, Algorithm 2, resembles Langevin dynamics with the score network as a learned gradient of the data density".
- Proposes the simplified objective $L_{\text{simple}}$ (Eq. 14), the unweighted mean squared error on the predicted noise, which discards the weighting of Eq. 12 and down-weights the small-$t$ terms; the paper reports it improves sample quality over the true bound (Section 3.4, Section 4.2).
- Fixes the reverse variances to the forward variances or to the posterior variance of the forward chain rather than learning them (Section 3.2); the paper reports learned variances lead to unstable training and poorer sample quality (Section 4.2).
- Reports FID 3.17 and IS 9.36 on unconditional CIFAR-10 at 1000 steps, with a U-Net backbone and group normalization, self-attention at 16 by 16 resolution (Section 4, Table 1).
- Reports that the lossless codelength gap between train and test is at most 0.03 bits per dimension, reads this as an inductive bias that makes diffusion models excellent lossy compressors, and shows that the sampling procedure is a progressive decoding that generalizes autoregressive decoding (Section 4.3, Algorithms 3 and 4).
- Reports that predicting the noise performs much better than predicting the posterior mean when trained with the simplified objective (Section 4.2, Table 2).

> [!notation]
> - $L_{\text{simple}}$ — the simplified training objective of Eq. 14.
> - $T_{\mathrm{steps}}$ — the number of steps of the forward and reverse chains; the source sets it to 1000.

## Limits

The paper has no theorem: its derivations are exact algebra on the variational bound under its own parameterizations, and every claim about what the trained model achieves is measured. The simplified objective is justified by sample quality on CIFAR-10 and LSUN, not by a bound on the likelihood it trades away; the paper reports that $L_{\text{simple}}$ is a weighted variational bound that emphasizes different aspects of reconstruction than the standard one. The forward variances are fixed constants chosen by hand, and the reverse variances are fixed to the forward variances or to the posterior variance without a principle that selects between them. The claim that the sampling procedure is a generalization of autoregressive decoding is an interpretation of the rate-distortion behavior, measured on CIFAR-10 only.