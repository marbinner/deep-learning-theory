---
type: paper
title: "Speed Limits for Deep Learning"
authors: [Inbar Seroussi, Alexander A. Alemi, Moritz Helias, Zohar Ringel]
year: 2023
venue: "arXiv preprint"
arxiv: "2307.14653"
summary: "Applies the thermodynamic speed limit to the training of networks. The training time is at least the squared transport distance between the first and last weight distributions over the temperature times the entropy production."
review: draft
---

## What it shows

The weights follow gradient flow of the training loss, with noise of a fixed temperature (Langevin dynamics) or without noise. The learning rate is one.

- **Equation (7) in Section 2.2**: the training time is at least the transport cost from the first to the last distribution of the weights, divided by the entropy production times the temperature. The cost is the smallest mean squared distance over all ways to pair the two distributions, that is, the square of the usual Wasserstein-2 distance, although the paper calls it the Wasserstein-2 distance. The paper credits the bound to earlier work on optimal transport and thermodynamics (derivation in Appendix A.3).
- **Equation (6)**: without noise, the entropy production times the temperature is the mean decrease of the loss. So from a fixed start to a fixed end, the time of gradient flow is at least the squared distance between them divided by the decrease of the loss.
- Section 3 gives the bound in closed form for linear regression and for networks in the regime of a fixed neural tangent kernel. In the second case, with power-law spectra, training takes a constant multiple of the bound when the residual is spread evenly enough over the eigenvectors.
- Section 4 trains small convolutional networks on parts of CIFAR-10. After a short inefficient stage, the training time stays within a roughly constant factor of the bound.

## Limits

- The bound needs the last state and the decrease of the loss, so it does not predict a training time in advance.
- It is for continuous time. The paper does not treat finite steps (Section 5).
