---
type: paper
title: "Generative Modeling by Estimating Gradients of the Data Distribution"
authors: [Yang Song, Stefano Ermon]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1907.05600"
summary: Noise contrastive score networks estimate the score of the data at several Gaussian noise levels by denoising score matching, and annealed Langevin dynamics samples from the data by following those scores from high noise down to zero.
review: draft
---

## What it shows

- Defines the score of a density as the gradient of its logarithm, and a score network trained to approximate the score of the data distribution; the two ingredients of the framework are score matching (for estimation) and Langevin dynamics (for sampling) (Section 2).
- States two difficulties of the manifold hypothesis (Section 3.1): the score of a distribution supported on a low-dimensional manifold is undefined in the ambient space, and score matching is inconsistent for such data; and the scarcity of training data in low-density regions hinders score estimation and slows the mixing of Langevin dynamics.
- Proposes perturbing the data with Gaussian noise of various magnitudes, training one network conditioned on the noise level on the scores of all the perturbed distributions (Section 3.2), and sampling with annealed Langevin dynamics (Algorithm 1): start from the highest noise level, run Langevin dynamics with step size tuned down as the noise level decreases.
- Gives two scalable score matching objectives: denoising score matching, which estimates the score of the noise-perturbed data and has the optimal network equal to the score of the perturbed distribution almost surely (Section 2.1, Eq. 2), and sliced score matching, which estimates the score of the unperturbed data with random projections at about four times the computation (Section 2.1, Eq. 3).
- Reports state-of-the-art unconditional generation on CIFAR-10: an inception score of 8.87 and an FID of 25.32 (Section 1, Table 1), with MNIST and CelebA results and image inpainting as representations experiments.
- Uses a U-Net backbone with dilated convolutions and CondInstanceNorm++ as the score network (Appendix A).

> [!notation]
> - $s_{\mathrm{src}}$ — the score network of the source, written `s_theta`: trained to approximate the score of the data distribution.
> - $q_{\sigma}$ — the distribution of the data perturbed by Gaussian noise; the source indexes the noise level by `i` and writes `sigma_i`.
> - $\sigma_{\star}$ — the noise level of a step of the annealed schedule; the source writes `sigma_i` for its levels.
> - $L_{\mathrm{lev}}$ — the number of noise levels of the annealed schedule; the source writes `L`.
> - $\alpha_{i}$ — the step size of Langevin dynamics at noise level $i$, proportional to $\sigma_{\star}^{2}$ over the largest noise level squared.

## Limits

The paper has no theorem: its statements about what score matching estimates and about Langevin dynamics are cited from Hyvärinen (2005) and from the consistency results it attributes to others, and its regularity conditions are those of those sources. The claim that annealed Langevin dynamics improves the mixing of Langevin dynamics is supported by a toy mixture of two Gaussians and by sample quality, not by a mixing-rate bound. The FID and inception numbers are measured on CIFAR-10 at $32\times 32$ with a single architecture; the paper does not vary the architecture to see how much of the quality comes from it.