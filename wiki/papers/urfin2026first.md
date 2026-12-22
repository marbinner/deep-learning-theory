---
type: paper
title: "First Learn, Then Memorize: The Spectral Bias of Diffusion Models"
authors: [Raphaël Urfin, Tony Bonnaire, Giulio Biroli, Marc Mézard]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.35377"
summary: "Shows for lazily trained denoisers that the tangent kernel has a group of large eigenvalues that carry the data distribution and a group of small ones that carry the training noises, learned later by a factor of n over d."
review: draft
---

## What it shows

- The training set is fixed, and each clean example is noised a fixed number of times. The kernel matrix of a lazily trained denoiser then has two groups of eigenvalues. The large ones belong to the principal directions of the data. The small ones belong to the noises that tell the copies of one example apart, and they are absent when each example has one noise (Theorem 2.1, Proposition 2.1).
- A mode is learned at a time inversely proportional to its eigenvalue. When $n$ grows in proportion to $d$, the second group is learned later than the first by a factor of order $n/d$ (Sections 2.1 and 2.3).
- When $n$ lies between two powers of $d$, the first group splits into one part for each polynomial degree, learned one after the other. The second group is again learned at a time of order $n/d$ in the same units, after all of them (Theorem 2.3).
- For isotropic data, the bias and the variance of the fitted score follow closed equations. At the end of training the bias does not vanish as the sample grows, while at the best ridge penalty it does (Theorem 2.2, Result 2.1).
- On face images, the kernel of an infinitely wide convolutional network has the same two groups. Keeping only the leading eigenvectors gives new faces, and keeping more than a number proportional to $n$ gives copies of the training set (Section 3.1, Figure 4).
- In a U-Net of finite width trained on 256 faces the two groups remain through training. A penalty that damps the second group keeps the fraction of copied samples at zero for 10,000 steps (Section 3.2, Appendix E.3).

## Limits

- The theory is for the lazy regime, one fixed diffusion time and a finite number of noises per example that are frozen before training. The paper lists these limits itself and says that a rigorous treatment of feature learning remains open (Section 4).
- The spectrum in the proportional regime is derived with the replica method, which the paper calls non-rigorous, and again by linear algebra for a large ratio $n/d$ (Appendices D.5 and D.6).
- The theorems are about the kernel matrix and the fitted score. No theorem is about generated samples.
- Full memorization, in which the score reproduces the training images, needs a sample size above every power of the dimension in this theory (Section 2.3).
- On face images the first group has about $n$ eigenvalues and not $d$, which the theory for independent sub-Gaussian entries does not predict (Section 3.1).
