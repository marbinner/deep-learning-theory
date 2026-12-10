---
type: paper
title: "Fantastic Generalization Measures and Where to Find Them"
authors: [Yiding Jiang, Behnam Neyshabur, Hossein Mobahi, Dilip Krishnan, Samy Bengio]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1912.02178"
summary: A large-scale study of more than 40 complexity measures on thousands of trained convolutional networks, which finds that several norm-based measures, including the spectral bound, correlate negatively with the generalization gap.
review: draft
---

## What it shows

- Trains 2187 convolutional networks on CIFAR-10 by varying seven hyperparameters with three values each (batch size, dropout, learning rate, depth, optimizer, weight decay, width), plus more than 10,000 further models on CIFAR-10 and SVHN, and evaluates more than 40 complexity measures by their rank correlation with the generalization gap, both overall (Kendall's $\tau$) and within each hyperparameter axis ($\Psi$).
- Finds that many norm-based measures perform poorly, and correlate negatively with the generalization gap when the optimizer injects randomness: the spectral bound of the form used by [[bartlett2017spectrally]] and [[neyshabur2018pacbayes]] has $\tau = -0.537$ and $\Psi = -0.434$, and is negatively correlated with the change of every hyperparameter, most strongly with depth (Section 4.2, Table 2). See [[The spectral bound is negatively correlated with the generalization gap across hyperparameters]].
- Finds that the path norm correlates positively with the generalization gap ($\tau = 0.373$, $\Psi = 0.311$), while sharpness-based measures, PAC-Bayesian bounds among them, perform best overall, and that the spectral bound nevertheless has the highest conditional mutual information with the gap because most of its predictive power is its correlation with depth (Sections 4.2 to 4.4).
- Proposes a granulated Kendall coefficient $\Psi$ and a conditional-independence test to separate a measure that predicts the effect of a hyperparameter from one that merely shares its cause.

> [!notation]
> - $\tau$ — Kendall's rank correlation coefficient between a complexity measure and the generalization gap over the trained models.
> - $\Psi$ — the granulated Kendall coefficient: the average, over the seven hyperparameter axes, of the rank correlation within the models that differ in that axis alone.

## Limits

- The study measures correlation, not causation; the paper says so and proposes the conditional-independence test as a partial remedy rather than a proof.
- All the models are convolutional networks of one family (Network-in-Network blocks) trained on two image datasets, so the findings are about that family and those datasets, not about every architecture.
- The measures are computed after batch normalization is fused into the preceding convolution, a choice the paper makes so that the measures are not changed by re-parameterization; the paper does not report the measures of networks with batch normalization left in place.
- The paper evaluates existing measures and proposes two alternative generalization bounds for expected and worst-case sharpness that put the parameter magnitudes into the prior (Section 4.3.1); the spectral measure it uses is the convolutional bound of Pitas et al. (2017), built on [[neyshabur2018pacbayes]], with the constants kept.
