---
type: paper
title: "The Local Learning Coefficient: A Singularity-Aware Complexity Measure"
authors: [Edmund Lau, Zach Furman, George Wang, Daniel Murfet, Susan Wei]
year: 2024
venue: arXiv preprint
arxiv: "2308.12108"
summary: Defines the local learning coefficient as the volume-scaling exponent of the low-loss region around a minimum and estimates it with stochastic-gradient Langevin dynamics.
review: draft
---

## What it shows

- Defines the local learning coefficient of a local minimum of the population loss as the exponent with which the volume of the set of parameters within a tolerance of the loss at that minimum grows as the tolerance shrinks, with a local multiplicity when the growth carries a logarithm (Definition 1). It is the local version of the learning coefficient of Watanabe (2009), which takes the whole parameter space instead of a neighbourhood.
- Proves that the coefficient is invariant under a local diffeomorphism of the parameter space that preserves the loss (Appendix C), and shows that the local free energy of a neighbourhood expands as the sample loss at the minimum times the sample size plus the coefficient times the logarithm of the sample size, up to lower-order terms (Appendix B, Eq. (21)).
- Defines an estimator of the coefficient from the expectation of the sample loss under a posterior localized at the minimum and tempered by the inverse logarithm of the sample size (Definition 2), and a scalable version whose expectation is taken over stochastic-gradient Langevin dynamics samples (Section 4.4, Eq. (13)).
- Reports that the estimator recovers the theoretical learning coefficient of deep linear networks from a thousand to a hundred million parameters, both at the true parameter and at a minimum found by SGD (Section 5.1 and Figure 3, Appendix J).
- Reports that in ResNet18 trained on CIFAR-10 a higher learning rate, a smaller batch size and a larger momentum each lower the estimated coefficient while raising test accuracy (Section 5.2 and Figure 1, Appendix K).

## Limits

The theoretical coefficient is available in closed form for few models, so for ResNet18 and the language model the estimates are compared between runs rather than against a known value (Section 5.2 and Appendix L). The estimator is a finite-sample approximation with a tunable localization scale and step size, and the paper reports negative estimates and divergent chains when these are not tuned (Appendix H). The link between the local coefficient and the free energy of the localized posterior rests on a conjecture about the localization scale that the paper leaves open (Appendix D), and the authors state that whether the connection between the coefficient and generalization holds outside the Bayesian setting is unknown (Appendix E).
