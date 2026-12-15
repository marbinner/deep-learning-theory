---
type: paper
title: "Generalization and Equilibrium in Generative Adversarial Nets (GANs)"
authors: [Sanjeev Arora, Rong Ge, Yingyu Liang, Tengyu Ma, Yi Zhang]
year: 2017
venue: "International Conference on Machine Learning (PMLR 70:224-232)"
arxiv: "1703.00573"
summary: Shows that GAN training can fail to generalize in standard metrics while generalizing in a weaker neural net distance, and that an approximate pure equilibrium exists in the generator/discriminator game at moderate sizes.
review: draft
---

## What it shows

- Training may appear successful while the trained distribution is far from the target in standard metrics such as the Jensen–Shannon divergence; generalization does occur for the neural net distance, which the paper calls a weaker metric (Theorem 3.1 and the discussion around it).
- An approximate pure equilibrium exists in the discriminator/generator game for a natural class of training objectives, when the generator class is an infinite mixture of generator networks and the generator and discriminator capacities and training set sizes are moderate: with $T = \tilde{O}(p)$ generators sampled from the mixture under a uniform distribution and the discriminator outputting the constant $1/2$, the pair is an $\varepsilon$-approximate equilibrium (Theorem 4.2, with the mixture folded into a larger network in Theorem 4.3).

> [!notation]
> - $T$ — the number of generators of the mixture the equilibrium is taken over, $T = \tilde{O}(p)$, as in Theorem 4.2 of [[arora2017generalization]].
> - $\varepsilon$ — the approximation parameter of the equilibrium, as in Theorem 4.2 of [[arora2017generalization]].
- The existence of an approximate equilibrium inspires a mix+gan training protocol, in which the generator is a mixture of generators; experiments on DCGAN and Wasserstein GAN show it improves their scores.

## Limits

- The equilibrium result is about the existence of a good pair of networks, not about what a training algorithm finds: the paper does not prove that gradient-based training reaches the equilibrium.
- The generalization result is about the neural net distance, which the paper calls a weaker metric; the paper does not quantify the weakness beyond the definition of the neural net distance.
- The experiments are on MNIST, CelebA and CIFAR-10; the paper compares against older versions of GAN training and does not test the equal-time-scale question of [[heusel2017gans]].

## What this note holds

The text is arXiv's rendering of 1703.00573, whose own record carries no journal reference; the venue "Proceedings of the 34th International Conference on Machine Learning, PMLR 70:224-232" comes from the proceedings page `https://proceedings.mlr.press/v70/arora17a.html`.