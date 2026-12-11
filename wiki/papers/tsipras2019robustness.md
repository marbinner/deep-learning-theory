---
type: paper
title: "Robustness May Be at Odds with Accuracy"
authors: [Dimitris Tsipras, Shibani Santurkar, Logan Engstrom, Alexander Turner, Aleksander Madry]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "1805.12152"
summary: Proves in a binary model with one moderately and many weakly correlated features that any classifier with high standard accuracy has low robust accuracy, and reports that adversarially trained networks lose standard accuracy as data grows.
review: draft
---

## What it shows

- Constructs a binary classification task in which one feature agrees with the label with probability $q \ge 1/2$, which the paper takes to be 0.95, and each of the other $d$ coordinates carries a mean of order one over the square root of $d$ in the direction of the label, so that averaging the weakly correlated coordinates gives standard accuracy above 99% (Section 2.1, Eq. (3)).
- Proves that any classifier with standard classification error $\beta_{\mathrm{std}}$ has robust accuracy at most $\frac{q}{1-q}\beta_{\mathrm{std}}$, which is $19\beta_{\mathrm{std}}$ at $q=0.95$, against an adversary whose radius is at least twice the mean of the weakly correlated coordinates (Theorem 2.1). For a correlation probability of 0.95, standard accuracy of 99% forces robust accuracy of at most 19%.
- Proves that, for a feature mean of at least four over the square root of the dimension and a correlation probability of at most 0.975, a soft-margin SVM of unit weight norm that minimizes the standard distributional loss reaches above 99% standard accuracy and below 1% robust accuracy against an adversary of radius at least twice the feature mean, while minimizing the adversarial loss instead gives a classifier with standard and robust accuracy equal to the correlation probability, for every radius below one (Theorem 2.2).
- Reports on MNIST, CIFAR-10 and a restricted ImageNet that adversarially trained networks have lower standard accuracy than standard ones once the training set is large enough, although robust training helps on small training sets (Figure 1).
- Reports that the loss gradients of robust models with respect to the input align with perceptually relevant features, and that their adversarial examples look like examples of another class, where those of standard models look like noise (Section 3, Figures 2 and 3).

> [!notation]
> - $q$ — the correlation probability of the first feature: the probability that it agrees with the label; the paper writes it as `p`.
> - $\beta_{\mathrm{std}}$ — the standard classification error; the paper writes it as `\delta`.

## Limits

The trade-off theorems are for one constructed distribution and for perturbations of radius at least twice the mean of the weakly correlated coordinates, where that mean is of order one over the square root of the dimension. The paper says the soft-margin SVM and the constant 0.975 are chosen for mathematical convenience and that the proofs adapt to other natural settings such as logistic regression. The empirical part is on MNIST, CIFAR-10 and restricted ImageNet with $\ell_2$- and $\ell_\infty$-bounded adversaries, and the source presents the observations about gradients and interpolations as exploratory. The paper does not claim that a trade-off exists for every data distribution: its point is that the distribution can make one inevitable.
