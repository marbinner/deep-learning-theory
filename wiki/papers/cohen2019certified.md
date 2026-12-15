---
type: paper
title: "Certified Adversarial Robustness via Randomized Smoothing"
authors: [Jeremy M. Cohen, Elan Rosenfeld, J. Zico Kolter]
year: 2019
venue: "International Conference on Machine Learning (ICML 2019), PMLR 97:1310-1320"
arxiv: "1902.02918"
summary: Proves a tight l2 robustness certificate for a classifier smoothed with isotropic Gaussian noise and reports certified accuracies on CIFAR-10 and ImageNet.
review: draft
---

## What it shows

- Defines the Gaussian-smoothed classifier of an arbitrary base classifier $f$: at an input the smoothed classifier returns the class that $f$ returns with largest probability when isotropic Gaussian noise of standard deviation $\sigma$ is added (Section 3, Eq. 1).
- Proves Theorem 1: if the base classifier assigns probability at least `p_A` to a class `c_A` and at most `p_B` to every other class under $\mathcal{N}(x,\sigma^2I)$, then the smoothed classifier predicts `c_A` throughout the $\ell_2$ ball whose radius is $\frac{\sigma}{2}$ times the difference of the standard normal quantiles of the two bounds, with no assumption on $f$.
- Proves Theorem 2 that this radius is tight under the assumption that the lower bound on the top class plus the upper bound on the runner-up is at most one: for any perturbation outside the ball there exists a base classifier consistent with the same class-probability bounds for which the smoothed classifier changes its prediction.
- Gives Monte Carlo procedures for prediction and certification (Propositions 1 and 2), with a failure probability that is a bound on the chance the certified radius is not valid.
- Reports approximate certified accuracies on CIFAR-10 with a 110-layer residual network and on ImageNet with a ResNet-50 base classifier, including a 49% certified top-1 accuracy on ImageNet at an $\ell_2$ radius of 0.5 (Table 1 and Figure 6), and compares the bound with those of Lecuyer et al. and Li et al.

## Limits

The guarantee is for an $\ell_2$ ball around a single input point, and for a classifier smoothed with isotropic Gaussian noise; the paper suspects that other noise distributions may lead to similar robustness guarantees for other perturbation sets such as general $\ell_p$ norm balls. The certificate is evaluated by Monte Carlo sampling: it holds with the stated failure probability and requires many samples to certify large radii, because the lower confidence bound on the top-class probability approaches one slowly with the number of samples. The reported accuracies are approximate certified test-set accuracies rather than exact ones (Section 4 and Appendix D), and the empirical tightness check on ImageNet is an attack that, among the examples that were correctly classified and certified robust at radius $R$, succeeded 17% of the time at 1.5 times the certified radius and 53% of the time at twice it (Section 4).
