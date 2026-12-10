---
type: paper
title: "Spectral Bias and Task-Model Alignment Explain Generalization in Kernel Regression and Infinitely Wide Neural Networks"
authors: [Abdulkadir Canatar, Blake Bordelon, Cengiz Pehlevan]
year: 2021
venue: Nature Communications 12(1), 2914
arxiv: "2006.13198"
doi: 10.1038/s41467-021-23103-1
summary: A replica calculation gives the typical generalization error of kernel regression for any kernel and data distribution, and names spectral bias and task-model alignment as its drivers.
review: draft
---

## What it shows

- Derives an analytical expression for the typical generalization error of kernel regression, by the replica method of statistical mechanics, valid for any kernel and data distribution, and checks it against experiments on real and synthetic datasets (Eq. (4)).
- Finds that the normalized modal errors of the Mercer modes are ordered by the kernel eigenvalues, so modes with large eigenvalues are learned first as the sample size grows; the paper names this ordering spectral bias (Eq. (5)).
- Names task-model alignment, the cumulative distribution of the target's power over the kernel modes, as the second driver of generalization: a target whose power sits in the top modes is learned at small sample sizes (Eq. (6)).
- Applies the formula to rotation-invariant kernels and spherically symmetric measures, where the learning curves show multiple episodes of descent, and to the neural tangent kernel of infinitely wide networks; shows that the non-monotonicity of a learning curve can be mitigated by regularization.

## Limits

The calculation is a typical-case one in the limit of an infinite number of samples: the formula is derived in a thermodynamic limit and checked against experiments, and no finite-sample guarantee is proved. The derivation assumes a replica-symmetric ansatz. The generalization error depends on the kernel only through its Mercer spectrum and on the target only through its alignment with that spectrum, so the theory predicts which kernel suits a task once the target's alignment with the spectrum is known, but chooses no kernel by itself, and it treats the kernel as fixed before training, as in the infinite-width limit.