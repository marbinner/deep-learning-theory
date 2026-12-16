---
type: paper
title: "Distributional Generalization: A New Kind of Generalization"
authors: [Preetum Nakkiran, Yamini Bansal]
year: 2020
venue: "arXiv preprint arXiv:2009.08092"
arxiv: "2009.08092"
summary: "Conjectures that interpolating classifiers behave like conditional density estimators, including the Agreement Property: classifiers trained on independent train sets agree on test inputs about as often as one is correct."
review: draft
---

## What it shows

- **The Agreement Property** (Section 5, Conjecture 2): for two classifiers trained independently on two independent train sets of the same size, sampled from the same distribution, the probability that they agree on a test input is close to the probability that either is correct on it — the test accuracy. The property is stated both in expectation over the train sets and with high probability over training, and it is an instantiation of the paper's indistinguishability conjecture: one can "swap $y$ for $f_2(x)$" because the two are indistinguishable by the classifier family.
- **Where it was measured** (Section 5.1, Figures 8 and 9): ResNet18 on CIFAR-10 and CIFAR-100 with the Myrtle10 kernel, varying the number of train samples, and the RBF kernel on Fashion-MNIST and decision trees on 92 UCI tasks; the property approximately holds for all pairs of identical classifiers, including when both have high test error. The experiments use standard training procedures with no additional hyperparameter tuning.
- **A proof for 1-nearest neighbors** (Appendix G.2, Theorem 2): under the regularity condition that two couplings of the nearest-neighbor rule — a random training input with its nearest neighbor in the other train set, and the two nearest neighbors in the two train sets of a random test input — are statistically close within a small distance, the test accuracy of the 1-NN classifier on a random test point equals to within that distance its agreement with a 1-NN trained on an independent train set. The regularity condition of Section 4.5 belongs to Theorem 1, which proves the Feature Calibration Property (Conjecture 1), not the Agreement Property; Theorem 1 does not extend to the $k$-nearest neighbor classifier, though it does to a randomized version that picks one of its neighbouring train points at random instead of taking the plurality vote (Section 4.5).
- **What it is not** (Sections 5.2, 5.3): the equality is not pointwise — for a given test input the probability of agreement is not close to the probability of correctness sample by sample — and the "easy/hard" decomposition in which every classifier gets easy points right and answers hard points uniformly at random, which would imply the property, does not match the measurements (Appendix E.3). The mechanism behind the property is left open.
- **Limits stated by the paper** (Section 2, "Uncertainty and Calibration"): the Agreement Property holds only on-distribution and degrades on off-distribution inputs, so it does not estimate out-of-distribution errors, and it gives only an average test error, not pointwise estimates.

## Limits

- The central claims are conjectures, not theorems: they do not specify exactly which classifier families and distributions they hold for, and the paper says so (Section 6). Only the 1-NN case is proved, under a regularity condition.
- The experiments are the paper's own: ResNet18 and kernels on CIFAR-10/100 and Fashion-MNIST, decision trees on UCI, with train sets of varying size; the two networks of a pair are trained on disjoint subsets and differ in data, and the paper does not study pairs trained on the same data with different seeds — that extension is due to Jiang et al. (2022).
- The arXiv record of `2009.08092` is a preprint (v2, October 2020, "Intro shortened; no new results"); this note quotes the preprint.