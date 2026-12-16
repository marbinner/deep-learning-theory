---
type: paper
title: "Sample weighting as an explanation for mode collapse in generative adversarial networks"
authors: [Aksel Wilhelm Wold Eide, Eilif Solberg, Ingebjørg Kåsen]
year: 2020
venue: "arXiv preprint"
arxiv: "2010.02035"
summary: "Argues that the non-saturating GAN generator objective reweights minibatch gradients by discriminator odds, favoring overrepresented modes, and tests a minimax-weighted rescaling variant."
review: draft
---

## What it shows

- Derives that the non-saturating generator's per-sample gradient is the minimax generator's per-sample gradient multiplied by the odds $(1-D_p(G(z)))/D_p(G(z))$, equivalently that the NS-GAN batch gradient is the minimax batch gradient with each sample weighted by that ratio (Section 2.2, Eqs. (4) and (5)).
- Argues heuristically in Section 2.3 that for data with two disjoint modes, one overrepresented among generated samples, the overrepresented mode is sampled more often and receives larger NS-GAN weights; because generated samples for different modes give conflicting gradients through shared generator parameters, the dominant mode's updates can erode the parameter configuration needed for the underrepresented mode, and the effect grows as that mode becomes rarer. The paper also notes that a mode with near-zero generated density has $1-D_p$ near zero and so is hard to discover.
- Designs MM-nsat, which keeps the minimax per-sample weights and rescales the minibatch gradient magnitude to approximate NS-GAN's. On the simple-network MNIST, CIFAR-10 and CAT 128x128 experiments it reports better mode coverage, stability and FID than NS-GAN; on downsampled FFHQ with simple convolutional networks it reports that MM-nsat avoids the collapse seen for NS-GAN from $32^2$ to $512^2$ and reaches much better FID at high resolution, while as a drop-in replacement in StyleGAN on FFHQ it performs reasonably but worse than NS-GAN at full resolution, with closely matched FID at lower resolution (Sections 3–4 and appendices S, T and U).
- Reports experiments with gradient magnitude normalized variants (MM-unit, NS-unit) in which matching magnitudes while changing sample weighting changes mode coverage, which the authors read as evidence that sample weighting rather than magnitude drives the difference in their experiments (Sections 3 and 4).

> [!notation]
> - $D$ — the discriminator; $D_p$ is its probability output and $D_l$ its pre-activation logit.
> - $G$ — the generator map in the source's notation.
> - $z$ — a latent vector, and $G(z)$ a generated sample.

## Limits

- The mode-dropping mechanism of Section 2.3 is a heuristic argument, not a theorem: the paper states that one mode's dominance "threatens" to erode the configuration for another, not a proved threshold or convergence result.
- The illustrative analysis uses two disjoint equiprobable modes, and the experiments do not isolate a low-probability mode in a controlled shared-parameter model.
- The proposed MM-nsat approximates the gradient magnitude by replacing the per-sample $D_p$ with its minibatch mean, so its relation to NS-GAN is approximate, and the paper notes relative weights can be disturbed across batches at small batch sizes (Section 2.2).
- The paper is a preprint and its experiments use simple networks unless stated, so its empirical conclusions are limited to the tested settings.
