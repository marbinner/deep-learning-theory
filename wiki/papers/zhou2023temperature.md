---
type: paper
title: "Temperature Balancing, Layer-wise Weight Analysis, and Neural Network Training"
authors: [Yefan Zhou, Tianyu Pang, Keqin Liu, Charles H. Martin, Michael W. Mahoney, Yaoqing Yang]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2312.00359"
doi: 10.48550/arXiv.2312.00359
summary: Turns the heavy-tailed self-regularization exponent into a training objective, balancing layer-wise effective temperatures through a per-layer learning-rate schedule, and reports that doing so improves test accuracy over SGD baselines.
review: draft
---

## What it shows

- Defines a per-layer "temperature" as the Hill-estimator power-law exponent of the layer's weight-matrix spectrum (the metric `PL_Alpha_Hill` of the heavy-tailed self-regularization program), reads a large exponent as an undertrained layer and a small one as an overtrained layer, and assigns each layer a learning rate linear in its exponent (Algorithm 1, Section 3).
- On CIFAR-10, CIFAR-100, SVHN and Tiny-ImageNet with VGG16/19, ResNet18/34 and WideResNet16-8/28-6 trained by SGD, the schedule outperforms the tuned cosine-annealing baseline in all settings and beats spectral-norm regularization in almost all of them, and on ResNet18/34 on CIFAR-100 beats SGDR, SGDP, Lookahead and LARS, the best-performing configuration in that comparison being TempBalance combined with SGDP (Section 4.2, Figures 3 and 4).
- Reports that the exponent metric "helps layers achieve temperature balance during training, exhibits strong correlations with model quality, and yields improved performance during testing" (Section 5).

## Limits

- The training runs are SGD-based on standard vision benchmarks; the only per-layer baseline the paper compares against is LARS, which assigns its rates by a trust-ratio rather than by a spectral metric, so how much of the gain comes from balancing the exponent rather than from per-layer schedules in general is left open.
- The motivation from the statistical mechanics of learning is heuristical; the paper's own analysis of the mapping from exponents to learning rates is a scale-invariance argument, not a derivation, and the Hill estimator it uses is chosen for robustness, "not the best estimator for fine-scale diagnostics" (Section 3).
