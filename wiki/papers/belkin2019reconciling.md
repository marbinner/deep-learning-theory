---
type: paper
title: "Reconciling modern machine-learning practice and the classical bias–variance trade-off"
authors: [Mikhail Belkin, Daniel Hsu, Siyuan Ma, Soumik Mandal]
year: 2019
venue: Proceedings of the National Academy of Sciences 116(32), 15849–15854
arxiv: "1812.11118"
doi: 10.1073/pnas.1903070116
summary: Names the double descent curve and argues that it unifies the classical U-shaped risk curve with the behaviour of interpolating models.
review: draft
---

## What it shows

- Names the [[double descent]] risk curve and argues that it contains the classical U-shaped curve and continues past the point of interpolation, where adding capacity lowers test risk again.
- Reports the curve for random Fourier features, random ReLU features, fully connected networks with one hidden layer, random forests and L2-boosting, on MNIST, CIFAR-10, SVHN, TIMIT and 20-Newsgroups, and for a synthetic model of periodic functions on the circle (Sections 2 and 3, Appendices C to E).
- Attributes the second descent to a small-norm inductive bias: the interpolating function of smallest norm is the smoothest one consistent with the data, and a larger class approximates it better.
- States, and sketches the proof of, the bound in Appendix A: for noiseless labels from a target in the Gaussian-kernel RKHS, every interpolating function in the space is uniformly close to the target, with an error falling exponentially in $(n/\log n)^{1/d}$ (Theorem 1).

## Limits

The evidence for the curve is empirical and the mechanism is posited. The theorem covers noiseless labels and targets in the Gaussian-kernel RKHS only, and the paper says so. [[loog2020brief]] point out that a peak at the interpolation threshold had been observed earlier.
