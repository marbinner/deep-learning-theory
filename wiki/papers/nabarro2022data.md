---
type: paper
title: "Data augmentation in Bayesian neural networks and the cold posterior effect"
authors: [Seth Nabarro, Stoil Ganev, Adrià Garriga-Alonso, Vincent Fortuin, Mark van der Wilk, Laurence Aitchison]
year: 2022
venue: "Proceedings of the 38th Conference on Uncertainty in Artificial Intelligence (UAI 2022), PMLR 180:1434–1444"
arxiv: "2106.05586"
summary: "Builds Bayesian neural network likelihoods that incorporate data augmentation by averaging predictions over augmentations, and finds that the cold posterior effect persists with these principled likelihoods."
review: draft
---

## What it shows

- Argues that treating each augmented image as an independent datapoint is invalid and that replacing each input by a random augmentation gives a perturbed log-likelihood rather than a valid likelihood (Section 3.1).
- Builds augmentation into the generative model by averaging logits or probabilities over the augmentation distribution, and derives multi-sample lower bounds on the resulting log-likelihoods; in the finite-orbit setting the likelihood is computed exactly (Section 3.2).
- With a ResNet-20 on CIFAR-10 and gradient-guided Monte Carlo, reconstructs that the cold posterior effect is largely absent without data augmentation and present with standard training-time augmentation (Section 4.2, Figure 3).
- Finds that the cold posterior effect persists with principled data-augmentation likelihoods: averaging logits over the full orbit and averaging probabilities over finite or full orbits; the exception is averaging logits over a finite orbit, which is the worst-performing method (Section 4.2 and Section 5).
- Concludes that the cold posterior effect cannot be dismissed as an artifact of an invalid augmented likelihood, and suggests the absence of the effect without augmentation may reflect a misspecified model that omits augmentation (Section 6).

## Limits

- The Bayesian experiment is a ResNet-20 on CIFAR-10 with one approximate sampler (GGMC) and does not cover other architectures or datasets.
- One principled setting, averaging logits over a finite orbit, does not show the effect, though the authors argue it is a poor model.
- The paper does not identify which remaining factor (curation, prior or another) causes the effect in its principled models.
