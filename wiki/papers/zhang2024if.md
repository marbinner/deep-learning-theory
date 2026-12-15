---
type: paper
title: "If there is no underfitting, there is no Cold Posterior Effect"
authors: [Yijie Zhang, Yi-Shan Wu, Luis A. Ortega, Andrés R. Masegosa]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.01189"
summary: "Argues that the cold posterior effect implies underfitting of the Bayesian posterior, with a theoretical characterization and experiments on Bayesian linear regression, small and large CNNs on MNIST, and data augmentation."
review: draft
---

## What it shows

- Defines the cold posterior effect as a negative derivative of the Bayes loss with respect to the inverse temperature at one, and proves that the empirical Gibbs loss of the tempered posterior decreases with the inverse temperature, with a strict floor for the Bayesian posterior; combining these shows that a cold posterior effect implies underfitting (Section 3, Theorem 2, Proposition 3 and Insight 1).
- Gives a condition characterizing when the Bayesian posterior is optimal: the derivative of the Bayes loss is zero exactly when updating the posterior with additional data from the generating distribution leaves the empirical Gibbs loss on the original training data unchanged (Theorem 4).
- Illustrates with exact Bayesian linear regression on synthetic overparameterized data that misspecified likelihood or prior can produce a cold posterior effect, while another misspecified likelihood produces a warm posterior effect (Section 4, Figure 1 and Appendix C.1).
- With small CNNs trained by SGLD on MNIST, a narrow Gaussian prior causes strong underfitting and a strong cold posterior effect that a flatter prior reduces; a tempered softmax likelihood also reduces it (Section 4, Figure 2).
- A larger CNN has less underfitting and a strongly alleviated cold posterior effect (Section 4, Figures 2 and 3).
- Argues that data augmentation creates a cold posterior effect only when it induces underfitting, and reports that standard data augmentation induces the effect on MNIST while pixel-shuffling augmentation does not (Section 5).

## Limits

- The formal definition of the cold posterior effect is one particular local characterization, the sign of the derivative of the Bayes loss at inverse temperature one.
- The experiments use small CNNs and SGLD on MNIST, Fashion-MNIST and CIFAR-10, not full Hamiltonian Monte Carlo on large benchmarks.
- The analysis says the effect requires underfitting and misspecification but does not single out one universal cause or fix.
