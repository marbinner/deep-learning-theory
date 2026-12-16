---
type: paper
title: "The Noise-Transmission Burden of Diffusion Network: Why Image Prediction Can Outperform Noise Prediction"
authors: [Gyeonghun Kang, Pengxi Liu, Bingshuo Qian, Xiang Cheng]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.34834"
summary: "Explains performance gaps between image and noise prediction through an input-bottleneck floor: noise prediction must transmit discarded input directions that image prediction need not recover."
review: draft
---

## What it shows

- For Gaussian corruption of clean data, image and noise prediction yield the same population-optimal clean-image estimate, but a noise predictor must be converted to a clean-image estimate by subtracting its scaled output from the noisy observation (Section 2).
- A rank-r linear input bottleneck with r below the input dimension imposes a noise-recovery floor of the discarded dimension at every noise level, and a clean-image denoising-error floor equal to the noise variance times that discarded dimension, even with unrestricted downstream computation; the optimal image-prediction risk remains bounded under the same bottleneck (Theorem 1 and Corollary 2).
- Output preconditioning with a skip coefficient changes the bottleneck floor for a general target; exact preconditioning cancels it and EDM attenuates it at high noise (Theorem 3 and Corollary 4).
- Without an input bottleneck, the additional width needed to approximate the population denoiser is characterized by the covariance spectrum of corrections beyond linear denoising (Theorem 5 and Corollary 6).

## Limits

- The lower bound is evaluated at a fixed interior time under squared loss and a linear input bottleneck; skip paths bypass the bottleneck model.
- The source analyzes representability and population risk under that architecture, not the outcome of finitely many gradient updates on the same examples.
- The source states that its population equivalence of predictors holds only for infinite-capacity or unconstrained function classes; the finite-network differences are explained by the information the architecture can retain.
