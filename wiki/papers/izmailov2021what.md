---
type: paper
title: "What Are Bayesian Neural Network Posteriors Really Like?"
authors: [Pavel Izmailov, Sharad Vikram, Matthew D. Hoffman, Andrew Gordon Wilson]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021), PMLR 139:4629–4640"
arxiv: "2104.14421"
summary: "Runs multi-chain full-batch Hamiltonian Monte Carlo on ResNet-20-FRN and CNN-LSTM and finds strong Bayesian model averages at temperature one, with little evidence for a cold posterior effect once data augmentation is turned off."
review: draft
---

## What it shows

- Parallelizes full-batch Hamiltonian Monte Carlo over hundreds of TPUs to sample the posterior of a ResNet-20-FRN on CIFAR-10 and a CNN-LSTM on IMDb without data augmentation (Sections 4 and 6).
- At temperature one, the Bayesian model average outperforms SGD and deep ensembles in accuracy and log-likelihood on both datasets; on IMDb, temperature one gives better accuracy and log-likelihood than every other temperature tried, while colder temperatures slightly improve the expected calibration error (Sections 6.2, 6.3 and 7).
- Posterior performance is robust to the scale of a Gaussian prior and similar for diagonal Gaussian, mixture of Gaussian and logistic priors; Bayesian neural networks are less robust than SGD and deep ensembles under input corruption (Sections 8 and 6.2).
- Appendix F reports that on a small fully connected MLP on MNIST, tempering to a temperature of $10^{-3}$ improves robustness to additive Gaussian input noise and performs comparably to SGD; the paper reports that HMC on CIFAR-10-C is worse than SGD and deep ensembles, and hypothesizes without testing that lowering the temperature would also improve robustness on CIFAR-10-C (Section 6.2 and Appendix F).
- Using the code of [[wenzel2020how]], Table 7 finds that on ResNet-20/CIFAR-10 the cold posterior effect is present with data augmentation and absent without it, for both batch normalization and filter response normalization; the main text identifies data augmentation as the key factor.

## Limits

- Full-batch HMC is computationally expensive and is used mainly on ResNet-20-FRN and CNN-LSTM; its experiments use no data augmentation, so they do not evaluate principled Bayesian data augmentation.
- The paper's conclusion is about the settings studied; it leaves incorporating data augmentation into Bayesian inference as future work.
- It finds that temperature can still help under distribution shift even when it is not needed for in-distribution accuracy or log-likelihood.
