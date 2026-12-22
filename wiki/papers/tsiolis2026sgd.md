---
type: paper
title: "SGD in Multiclass Logistic Regression: Sequential Learning and Scaling Laws"
authors: [Konstantinos Christopher Tsiolis, Denny Wu, Christos Thrampoulidis, Murat A. Erdogdu]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.07868"
doi:
summary: "Proves that softmax regression on nearly orthogonal classes learns the classes in the order of their frequency, and that power-law frequencies give power-law cross-entropy curves in time, examples and model size."
review: draft
---

## What it shows

The model is a linear softmax classifier trained from zero on the cross-entropy. The inputs are orthonormal class means plus noise of size $\sigma$, and the class frequencies fall as $i^{-\alpha}$.

> [!notation]
> - $\alpha$ — the exponent with which the class frequencies fall.

- **Lemma 2.1**: without noise the time to learn a class is inversely proportional to its frequency, exactly and for any frequencies ([[In softmax regression on orthonormal class means a class is learned after a time inverse to its frequency]]).
- **Theorem 2.6**: under gradient flow the loss stays at a plateau, then falls as $t^{-(1-1/\alpha)}$ up to logarithms, then as $1/t$, for times up to a constant over $\sigma$ ([[The cross-entropy of softmax regression on power-law classes falls as a power of time until a time set by the noise]]).
- **Theorem 3.1**: with the inputs projected on $m$ principal components, a term $m^{-(\alpha-1)}$ is added, which gives a compute-optimal split between model size and time ([[Softmax regression on the leading principal components has a compute-optimal power law]]).
- **Theorems 4.1 and 4.3**: one-pass SGD follows the same curves at a small enough learning rate ([[One-pass SGD follows the power-law cross-entropy curve of gradient flow at a small learning rate]]).
- With the squared loss after the softmax the last phase falls as $t^{-1/2}$ instead of $1/t$ (Remark 2.5, Appendix E).
- **Experiment (Appendix F)**: on frozen ResNet-18 features of ImageNet with power-law class frequencies, the learning time of a class grows as a power 1.16 to 1.18 of the inverse frequency, instead of 1.

## Limits

- The model is linear, and its classes do not share features. No representation is learned.
- The theorems stop at a time of order $1/\sigma$. For large noise this is before the loss leaves the plateau.
- The results for SGD are for one pass and a small learning rate.
- The exponent comes from class frequencies that are put in as a power law. The paper does not measure them on a real task to predict a loss curve.
