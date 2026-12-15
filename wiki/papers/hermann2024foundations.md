---
type: paper
title: "On the Foundations of Shortcut Learning"
authors: [Katherine L. Hermann, Hossein Mobahi, Thomas Fel, Michael C. Mozer]
year: 2024
venue: ICLR 2024
arxiv: "2310.16228"
summary: "Separates predictivity from availability of a feature, measures shortcut bias of trained models on synthetic two-feature data, and proves kernel-regime ReLU networks are sensitive to availability while linear networks are not."
review: draft
---

## What it shows

- Defines shortcut bias as the reliance of a trained model on the more-available, less-predictive feature beyond the reliance of an optimal (LDA) classifier, on synthetic datasets generated from two class-conditioned Gaussian latent features with amplifications and nesting as the factors of availability (Section 3).
- Reports that with matched predictivity, models prefer the more-available feature, and that with sufficiently high availability deep nonlinear models prefer the less-predictive but more-available shortcut feature to the more-predictive but less-available core feature; depth and nonlinearity of the activation increase the bias (Section 4, Figures 2 and 3).
- Reports that ResNet-18 shows a shortcut bias when the availability of the less-predictive feature is instantiated as a larger pixel footprint (Section 5, Figure 4), and that on Waterbirds and CelebA vision models rely on a non-core feature more than a Bayes-optimal classifier would, and respond to background manipulations (Section 7, Figure 6).
- Proves, in a two-layer fully connected network in the kernel (large-width) regime with a Gaussian-mixture input distribution of small covariance and a quadratic approximation of the ReLU kernel, that the alignment sensitivity of a linear network to a rescaling of each feature vanishes to every order (Theorem 3, also Theorem 5), while for the ReLU network the first non-vanishing difference of the sensitivities is of order nine and has the sign of the difference of the squared means weighted by the squared amplifications, times the difference of the amplifications (Theorem 4, also Theorem 6): the ReLU network is biased toward the more-available feature, with an explicit trade-off against predictivity (Section 6, Appendices H and I).

## Limits

- The theory is for one-hidden-layer fully connected networks in the kernel regime, under an asymptotic approximation of a small input covariance and a quadratic approximation of the ReLU kernel; the source checks the approximations numerically (Appendix I) and the empirical part is on finite MLPs and ResNets, not proved about them.
- The theorems are about the sensitivity of the alignment of the kernel regression's prediction to a rescaling of the two latent features, not about training dynamics or about a trained finite network; the empirical shortcut bias is a probe-based measure of feature reliance, not a test error.
- The generative framework fixes the shortcut to be the more-available, less-predictive feature (its main experiments take the core predictivity to be $0.9$ and the shortcut's lower but still predictive, with the shortcut at least as available); the trade-off region where the less-available feature wins is computed from the sign formula (Figure 5 of the source) and simulated in Appendix I. The experiments sweep amplification ratios at least one and shortcut predictivities below the core's, so they stay on the more-available side of the trade-off: the note's reading, not a claim of the paper.
- This note's characterisation of the paper's scope: it is a theory-and-measurement account of which feature a model leans on; it proposes no mitigation, and it measures nothing about training past the point where the training loss reaches zero.