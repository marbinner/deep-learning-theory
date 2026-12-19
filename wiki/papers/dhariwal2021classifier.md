---
type: paper
title: "Diffusion Models Beat GANs on Image Synthesis"
authors: [Prafulla Dhariwal, Alex Nichol]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2105.05233"
summary: Introduces classifier guidance, which conditions a diffusion model with the gradient of a classifier trained on noisy images, and reports the precision-recall trade-off it produces on ImageNet.
review: draft
---

## What it shows

- Derives the classifier-guided reverse transition: sampling from the transition tilted by the classifier likelihood is approximated by shifting the mean of the Gaussian transition by the covariance times the classifier gradient (Section 4.1, Eq. 2, and Algorithm 1), and the deterministic DDIM variant replaces the noise prediction by one adjusted with the classifier gradient (Section 4.2, Eq. 14, Algorithm 2).
- Scales the classifier gradient by a constant and observes that the gradient scale $s$ larger than $1$ samples from a distribution proportional to the classifier likelihood raised to the power $s$, which sharpens it towards the modes of the classifier (Section 4.3).

> [!notation]
> - $s$ — the scale by which the classifier gradient is multiplied in classifier guidance.
- Reports on ImageNet that classifier guidance improves precision at the cost of recall, that FID is best at an intermediate gradient scale, and that guidance is strictly better than BigGAN-deep when trading off FID for Inception Score, while the precision/recall trade-off is "less clear cut": classifier guidance is only a better choice up until a certain precision threshold (Section 4.3, Table 4, Figures 4 and 5).

## Limits

The classifier must be trained on the same noising distribution as the diffusion model, so it is generally not possible to plug in a standard pre-trained classifier ([[ho2022classifierfree]], Section 1), and the guidance is a gradient-based attack on that classifier (the paper does not discuss this interpretation; [[ho2022classifierfree]] raises it). The derivation of the guided transition assumes the classifier's log-likelihood has low curvature compared to the inverse transition covariance $\Sigma^{-1}$, an approximation the paper calls reasonable in the limit of infinite diffusion steps, where $\lVert\Sigma\rVert\to 0$ (Section 4.1). The experiments measure FID, sFID, Inception score, precision and recall on ImageNet and do not analyze the distribution the guided sampler samples from.