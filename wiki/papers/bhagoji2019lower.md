---
type: paper
title: "Lower Bounds on Adversarial Robustness from Optimal Transport"
authors: [Arjun Nitin Bhagoji, Daniel Cullina, Prateek Mittal]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1909.12272"
summary: Expresses the best possible adversarial classification error over all measurable classifiers through an optimal transport cost, solves the Gaussian case, and computes image-dataset lower bounds.
review: draft
---

## What it shows

- Defines an adversarial cost between two points as one when their perturbation neighborhoods are disjoint and zero otherwise, and proves that the optimal transport cost between the class-conditional distributions equals one minus twice the best adversarial error over all measurable classifiers (Theorem 1, Section 3.2).
- For binary Gaussian class conditionals with opposite means and common covariance, under a norm ball whose unit ball is closed, convex, absorbing and origin-symmetric, proves that the optimal adversarial loss has a closed form through the complementary standard Gaussian cumulative distribution evaluated at the solution of a convex program in the mean, the covariance seminorm and the adversarial budget, and that linear classifiers attain it (Theorem 2 and Lemma 1, Section 4).
- Shows that when the norm of the data covariance matches the adversarial unit ball the same linear classifier is optimal for every budget, while for an $\ell_\infty$ adversary with isotropic covariance the optimal classifier changes with the budget, which the paper states establishes a trade-off between benign accuracy and robust accuracy (Section 4.1).
- Computes the transport lower bound for empirical MNIST, Fashion-MNIST and CIFAR-10 class pairs and compares it with robustly trained convolutional and residual networks (Section 6).
- Recovers and sharpens the Gaussian sample-complexity results of Schmidt et al. by evaluating the optimal loss under a Gaussian prior on the class mean (Section 5, Theorem 3).

## Limits

Theorem 1 characterizes the optimum over all measurable classifiers for binary classification with equal class priors; for a restricted hypothesis class the cost gives only a lower bound on the adversarial error. The explicit Gaussian solution is for two Gaussian class conditionals with the same covariance and an origin-symmetric convex perturbation ball, and the paper leaves non-Gaussian distributions and multiclass classification for future work (Section 7.1). The empirical bounds are for empirical class-conditional distributions and are compared with attacks rather than with the true optimum.

> [!notation]
> - $Q$ — the complementary cumulative distribution function of the standard normal distribution.
> - $\alpha^\star$ — the optimal value of the convex program in the class mean, the covariance norm and the adversarial budget.
