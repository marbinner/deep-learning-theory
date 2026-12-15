---
type: paper
title: "Disentangling the Roles of Curation, Data-Augmentation and the Prior in the Cold Posterior Effect"
authors: [Lorenzo Noci, Kevin Roth, Gregor Bachmann, Sebastian Nowozin, Thomas Hofmann]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.06596"
summary: "Separates the roles of curation, data augmentation and the prior in the cold posterior effect with stochastic gradient MCMC on image datasets, finding that each of the three can produce the effect."
review: draft
---

## What it shows

- With SG-MCMC on the full SVHN and CIFAR-10 datasets without data augmentation, temperature one is close to optimal and the cold posterior effect is absent (Section 4, Figure 1).
- Reproduces the cold posterior effect when data augmentation is used on SVHN and CIFAR-10 (Section 4.1, Figure 3).
- With synthetic curation by several labellers on SVHN, there is no cold posterior effect when only the training set is curated, but there is one when both training and test sets are curated (Section 4.1, Figure 2).
- On SVHN without data augmentation, random subsampling of the training set creates a cold posterior effect that is stronger for smaller sample sizes, and a toy 1-hidden-layer MLP on 2D Gaussian clusters shows the effect strengthening as $n$ decreases (Sections 4.1 and 4.3).
- Uses the ratio of cross-entropy at the optimal temperature to that at temperature one as a measure of the effect and concludes that the cold posterior effect has multiple causes, with the prior implicated when its relative influence grows.

## Limits

- The experiments use approximate SG-MCMC with ResNet-20, a toy MLP, a fully connected network on MNIST and a CNN-LSTM on IMDb, not exact inference or full HMC.
- The synthetic curation procedure is a simplified model in which neural networks play the labellers and both train and test labels are simulated.
- The paper does not find a single cause or a practical fix; it leaves incorporating data augmentation into Bayesian inference as an open problem.
