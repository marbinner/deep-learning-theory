---
type: paper
title: "Dissecting Adam: The Sign, Magnitude and Variance of Stochastic Gradients"
authors: [Lukas Balles, Philipp Hennig]
year: 2018
venue: International Conference on Machine Learning (ICML)
arxiv: "1705.07774"
summary: Interprets Adam as the sign of a momentum estimate times a variance-adaptation factor, and compares sign descent with stochastic gradient descent on stochastic quadratic problems.
review: draft
---

## What it shows

- Rewrites the Adam update as the sign of the momentum times a factor that depends on the relative variance of the gradient, so that Adam is a variance-adapted sign descent (Section 1.1).
- Derives the expected improvement of sign descent and of stochastic gradient descent for a stochastic quadratic problem at a point, under the optimal local step size, and reads from the two formulas when the sign direction is better (Section 2.1 and Appendix B.2).
- Observes that gradient noise and the eigenspectrum of the quadratic interact in the improvement of stochastic gradient descent but not in that of sign descent (Section 2.1).
- Compares momentum sign descent with Adam and momentum SGD on four training problems, and reports that, with the exception of its character-level language-modelling problem (P4), the sign aspect accounts for most of the difference between Adam and momentum SGD (Section 6.2 and Figure 5).

## Limits

The comparison on quadratic problems is local: it compares one step at one point under the optimal step size, not the trajectory or the final loss. The experiments are four problems with tuned step sizes, and the paper says that the usefulness of the sign aspect is problem-dependent (Section 6.2).
