---
type: paper
title: "Analyzing Learning-Dynamics Across Loss and Prediction Choices for Diffusion Models"
authors: [Dongwoo Kim]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2611.17967"
summary: "Separates loss-space choices from prediction-space choices in diffusion training and studies the timestep reweighting and bottleneck error floors that distinguish them."
review: draft
---

## What it shows

- Fixing the prediction space as clean data, noise or velocity, any choice of loss space is exactly a timestep-weighted squared loss on the same prediction error, so all loss spaces have the same Bayes-optimal predictor (Proposition 1 and Table 1).
- A rank-m linear bottleneck compressing a D-dimensional noisy input imposes an irreducible squared-error floor of D minus m on noise and velocity prediction, whereas clean-data prediction can exploit low-dimensional data structure (Theorem 4 and Corollary 5).
- Converting prediction errors between spaces scales them by prediction-dependent factors, which yields different necessary conditions on bottleneck capacity for clean-data, noise and velocity prediction (Proposition 6 and Corollary 7).
- Experiments with U-Net and JiT on CIFAR-10, Imagenette and ImageNet-256 support the predicted loss ordering and bottleneck floor (Section 5 and Appendices B–C).

## Limits

- The finite-capacity explanation for loss-space quality differences is heuristic (Proposition 2), stated with explicit modelling assumptions that include a capacity-allocation ansatz and high-timestep sensitivity of natural images.
- The bottleneck floor is proved for the stated linear input bottleneck model and population squared loss; the source notes that U-Nets and skip paths bypass that model.
- The paper analyzes the population-optimal predictor for each prediction and loss space, not the parameter-level result of finitely many gradient updates on a fixed finite batch.
