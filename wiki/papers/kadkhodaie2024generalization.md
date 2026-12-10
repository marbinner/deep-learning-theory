---
type: paper
title: "Generalization in diffusion models arises from geometry-adaptive harmonic representations"
authors: [Zahra Kadkhodaie, Florentin Guth, Eero P. Simoncelli, Stéphane Mallat]
year: 2024
venue: "International Conference on Learning Representations (ICLR), 2024"
arxiv: "2310.02557"
summary: "Two denoisers trained on disjoint subsets of a large image set learn nearly the same score and generate nearly the same samples, which the paper attributes to a geometry-adaptive harmonic inductive bias."
review: draft
---

## What it shows

- For a UNet denoiser trained on subsets of face images, the denoising error on the training and test sets becomes equal at $n = 10^{5}$ training images, and the model no longer overfits (Section 2.2, Figure 1).
- Two denoisers trained on non-overlapping subsets of size $n = 10^{5}$ generate nearly identical samples from the same noise, while their samples are not close to their own training images (Section 2.2, Figure 2). The source calls this convergence of model variance generalization.
- The eigenvectors of the denoiser Jacobian form a geometry-adaptive harmonic basis, with oscillations along contours and in smooth regions, and the coefficients of a clean image are sparse in it (Section 3.2, Figure 3).
- On the geometric class of images with regular contours that the source calls `C^alpha`, for which bandlet bases are near-optimal, the UNet denoisers reach the optimal PSNR slope; on images supported on a low-dimensional manifold, they keep additional geometry-adaptive harmonic components and fall below the optimal slope (Section 3.2, Figures 4 and 5).

## Limits

- The evidence is empirical: a UNet on face and bedroom images at sizes from $1$ to $10^{5}$, and a BF-CNN on face images at sizes from $1$ to $10^{4}$ and on bedroom images at $n = 20{,}000$. The paper gives no theorem that a trained denoiser converges to a geometry-adaptive harmonic basis.
- The paper defines generalization as near-zero model variance, not as a small distance to the true image density; it says model bias is measured separately.
- The transition size depends on the architecture, the image size and the data distribution (Appendix B.2; Appendix B.4 for the image size), and the paper reports no law for it.
- The paper does not show that memorization is absent at all larger sizes or for every dataset; it reports the sizes it tried.
