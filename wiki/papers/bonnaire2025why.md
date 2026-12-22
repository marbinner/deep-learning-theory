---
type: paper
title: "Why Diffusion Models Don't Memorize: The Role of Implicit Dynamical Regularization in Training"
authors: [Tony Bonnaire, Raphaël Urfin, Giulio Biroli, Marc Mézard]
year: 2025
venue: "NeurIPS"
arxiv: "2505.17638"
summary: "Measures in U-Nets, and calculates for a random features denoiser, that good samples appear at a training time that does not depend on the size n of the training set and copies at a time proportional to n."
review: draft
---

## What it shows

- U-Nets trained on grayscale faces generate good faces after a number of steps that does not depend on the number $n$ of training images. They start to copy training images after a number of steps proportional to $n$. Between the two times they generate new faces (Section 2, Figure 2).
- Both times fall as the inverse of the base width of the network, in curves for the widths 16, 32 and 64 (Section 2, Figure 3).
- The copying time is proportional to $n$ also with full-batch updates, where every example is used once at each step whatever $n$ is. It is so with Adam too, after far fewer steps than with SGD (Appendix A, Figure 7).
- The same two times appear in a small residual network that learns a mixture of two Gaussians in eight dimensions, and the copying time stays proportional to $n$ when that network is given the class (Appendix B).
- For a denoiser with random features and a trained linear readout, the training dynamics can be solved. Its modes form two groups in the limit of proportional $n$, $d$ and number of features. One is learned at a time of order one that does not depend on the sample. The other is learned at a time of order $n/d$ and makes the test loss rise (Section 3, Theorems 3.1 and 3.2; Appendix C).

## Limits

- The image experiments are on faces of $32 \times 32$ pixels, with unconditional U-Nets of 0.26 to 16 million parameters, most of them trained with SGD. The paper leaves the effect of the optimizer, of conditioning and of a wider range of network sizes to later work (Section 4).
- The theory is for a network whose first layer is never trained, at one fixed diffusion time. It is about losses and not about generated samples: that the second time is the time of copying is an interpretation.
- The spectrum comes from the replica method and from a Gaussian equivalence that the paper outlines and does not prove. The paper calls the replica part not mathematically rigorous and states Theorem 3.2 as informal (Appendix C).
- The laws for the width are read off from curves that fall on one another after rescaling. No exponent is fitted.
