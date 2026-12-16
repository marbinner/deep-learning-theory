---
type: paper
title: "On the Convergence and Robustness of Adversarial Training"
authors: [Yisen Wang, Xingjun Ma, James Bailey, Jinfeng Yi, Bowen Zhou, Quanquan Gu]
year: 2021
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML 2019), PMLR 97:6586-6595"
arxiv: "2112.08304"
summary: Proposes a first-order stationarity criterion (FOSC) for the inner maximization of adversarial training and proves that training on gradually stronger adversarial examples converges to a stationary point.
review: draft
---

## What it shows

- Proposes FOSC, the first-order stationarity measure of a candidate adversarial example in the perturbation ball, as a criterion of the convergence quality of the inner maximization, and reports on CIFAR-10 that it correlates with the adversarial strength and with the final robustness of the trained model more consistently than the loss (Section 3, Figures 1 and 2).
- Reports that the convergence quality of the inner problem early in training does not predict, and can work against, the final robustness: replacing the first 20 epochs of ten-step projected gradient descent training by one-step fast gradient sign examples improves both the later FOSC distribution and the final robustness (Section 3.2, Figure 3).
- Proposes a dynamic training strategy that stops each adversarial example once its FOSC falls below a threshold that decreases linearly over training (Algorithm 1), and reports robustness gains over standard projected gradient descent adversarial training on MNIST with a 4-layer CNN and on CIFAR-10 with an 8-layer CNN, and on CIFAR-10 with the WideResNet of [[madry2019towards]] (Tables 1, 2 and 3).
- Proves that under gradient-Lipschitz conditions on the loss, local strong concavity of the loss in the input inside the ball, and bounded stochastic-gradient variance, the output of the dynamic training converges to a first-order stationary point at a rate that degrades with the FOSC precision of the inner maximization (Theorem 1, with Assumptions 1 to 3).

## Limits

The convergence theorem is for the inner maximization solved only approximately, its Assumption 2 (local strong concavity of the loss in the input) is a condition the paper itself notes is inherited from the relation between robust and distributional robust optimization rather than verified on networks, and the FOSC-quality findings are measurements on CIFAR-10 and MNIST with the paper's own attack settings. The paper was presented as an ICML 2019 long talk and published in its proceedings, PMLR 97:6586-6595; this note carries the arXiv identifier, whose first version is of 2021 and whose latest version, of 2022, fixes bugs in the proof of Theorem 1.
