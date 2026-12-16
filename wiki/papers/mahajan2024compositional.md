---
type: paper
title: "Compositional Risk Minimization"
authors: [Divyat Mahajan, Mohammad Pezeshki, Charles Arnal, Ioannis Mitliagkas, Kartik Ahuja, Pascal Vincent]
year: 2024
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML) 2025"
arxiv: "2410.06303"
doi:
summary: "Characterizes extrapolation under compositional attribute shifts by the discrete affine hull of the training groups and gives a compositional risk minimization procedure and sample-size guarantee."
review: draft
---

## What it shows

- Formulates compositional shift between a training distribution over attribute vectors and a test distribution whose support lies in the Cartesian product of the marginal supports, with the conditional input distribution unchanged (Section 2.1).
- Defines the discrete affine hull of the training attribute vectors as the attribute vectors whose one-hot encodings lie in the affine hull of the training attribute vectors' one-hot encodings (Section 3.1).
- Theorem 1: for additive energy distributions, perfect conditional density estimates on the training groups extrapolate exactly to every group in the discrete affine hull (Section 3.2). Theorem 2: a two-step compositional risk minimization classifier trained only with group labels on the training groups matches the test posterior whenever the test support lies in the discrete affine hull (Section 3.3).
- The paper states in Section 3.3 and Appendix D.6 that confinement to the discrete affine hull is necessary for this extrapolation.
- Theorem 3: if the alphabet size `d` is sufficiently large and the number of sampled attribute vectors is at least twice a constant times the sum of the number of attributes times the alphabet size and the alphabet size times the logarithm of the alphabet size, then the discrete affine hull contains all attribute combinations with probability greater than one minus the reciprocal of that constant, so the procedure extrapolates to the full Cartesian product from almost linearly many training groups, with the stated bound `2c(md + d log d)` (Section 3.3, with the source writing the number of attributes as `m` and the alphabet size as `d`).
- Experiments on image and text datasets with group shifts find that the compositional risk minimization classifier is more robust to held-out groups than ERM, group DRO and logit-adjustment baselines, and that extrapolating the bias term is necessary (Section 5).

## Limits

All exact extrapolation results assume additive energy distributions and exact training-group posteriors (or density estimates). The classifier needs the test-time group prior, and uniform prior is used when it is unknown. The generative density-based version is not trained in the experiments because of the partition function. The theory is for discrete attribute vectors, and the experiments are classification benchmarks with group labels.
