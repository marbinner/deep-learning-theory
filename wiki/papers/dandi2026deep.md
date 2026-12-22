---
type: paper
title: "Deep Learning as Neural Low-Degree Filtering: A Spectral Theory of Hierarchical Feature Learning"
authors: ["Yatin Dandi", "Matteo Vilucchio", "Luca Arnaboldi", "Hugo Tabanelli", "Florent Krzakala"]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.13612"
summary: Proposes a layer-by-layer spectral procedure as a surrogate for early feature learning in deep networks, proves the form of the first gradient steps under separated scales, and compares it with gradient descent on CIFAR-10.
review: draft
---

## What it shows

- Defines neural low-degree filtering: at each layer, average the label times the outer product of the current representation with itself, keep the eigenvectors with the largest eigenvalues in absolute value, project on them, and pass the result through a random non-linear map to the next layer (Section 2.2, Algorithm 1).
- Proves the form of the early steps of layerwise gradient descent on the squared loss, when every later layer starts at a vanishing scale relative to the one before it: each weight moves by a multiple of the label-weighted mean of the layer's input, plus a multiple of the label-weighted covariance applied to the weight, plus a remainder (Proposition 1 and Theorem 2 of Appendix A).
- Characterizes the selected features as the functions of unit norm in the kernel space of the previous layer whose square correlates most with the label, and proves that they converge as the width grows when the eigenvalues are separated (Theorem 1).
- Analyses a quadratic two-level Gaussian target: the part of the random-feature operator that lies along the planted directions has the same limit as an idealized estimator above a sample size smaller than the one that a kernel method needs (Appendix F, Theorem 3).
- Compares with gradient descent on CIFAR-10 reduced to animals against vehicles: the procedure matches or exceeds gradient descent with few data or early in training, and the features of a network trained one layer at a time grow towards those of the procedure one layer at a time (Figures 1, 4 and 5).

## Limits

- The theorem on gradient descent covers a window that is short: its number of steps times the learning rate is a small constant times the scale of the layer. That training aligns the weights with the leading eigenvectors is an extrapolation of the update beyond this window, and the paper puts the surrogate forward as a hypothesis (Section 2.1, Eq. (5), and Theorem 2).
- With all layers trained together, the features do not appear one layer after another (Section 4.2 and Figure 5).
- The sample size at which a feature emerges is a criterion that compares its signal with the noise of the sample. The paper bounds the noise under an assumption on the features (Appendix H, Theorem 5) and compares the criterion with CIFAR-10, where it gives the order and the rough scale and not an exact threshold (Section 3.1, Figure 6 and Appendix J.5).
- The paper names the long-time dynamics, corrections beyond second order, attention, the reuse of data and backward feature correction as open (Section 5).
- The experiments on images are presented as illustrations of the theory, not as a competitive training method (Section 4.2).
