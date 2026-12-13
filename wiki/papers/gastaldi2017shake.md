---
type: paper
title: "Shake-Shake regularization (Gastaldi, 2017)"
authors: [Xavier Gastaldi]
year: 2017
venue: "arXiv preprint"
arxiv: "1705.07485"
summary: "Replaces the summation of the parallel branches of a multi-branch residual block by their random affine combination, with new random weights before each forward and each backward pass."
review: draft
---

## What it shows

- Replaces, in a multi-branch network, the standard summation of the parallel branches of a residual block with a stochastic affine combination: on a 2-branch pre-activation residual block, the output during training is the input plus each residual branch scaled by a coefficient drawn uniformly from the unit interval or by its complement (Section 1.2, Eq. (2)).
- Overwrites every scaling coefficient with new random numbers before each forward pass and again before each backward pass; the paper reads the repeat of this update before the backward pass as the key to making the method work (Section 1.2, Section 1.3), and sets all coefficients to their expected value of one half at test time (Section 1.2).
- Reads the method as a form of drop-path where the branches are scaled down instead of being dropped, and as differing from shakeout and whiteout in scaling the whole branch by one scalar rather than multiplying element-wise with a noise tensor (Section 1.2).
- At the image level of application, a different scalar is drawn for each image of the mini-batch in each residual block (Section 2.1.2).
- Reports 2.86% test error on CIFAR-10 with a 26 2x96d Shake-Shake-Image model, the average of 5 runs, and 15.85% on CIFAR-100 with a 29 2x4x64d ResNeXt under shake-even regularization, the average of 3 runs (Section 2, Tables 1 and 2).
- Reports that the method also works on an architecture without skip connections (architecture A of its Table 5), and that without Batch Normalization it works only at a narrowed interval for the coefficient on a reduced-depth model, diverging outside it (Section 5, Table 5), and that the regularization strength is linked to how far the backward coefficient is from the forward one (Section 4, Table 4).

## Limits

The paper is empirical: it reports test errors on CIFAR-10 and CIFAR-100 for its own 2-branch residual models and proves nothing about why the method regularizes. Its accounts of the mechanism are stated as readings of the measurements: the correlation between the two branches is reduced by the regularization, which "would support the assumption that the regularization forces the branches to learn something different" (Section 3), and the strength results are observations "that could be useful when trying to control with more accuracy the strength of the regularization" (Section 4). On architecture B, one convolutional layer per branch, the regularization no longer works and the forward shake has no effect on the cost function (Section 5). The exact dynamics are left as a question for future work (Section 6).
