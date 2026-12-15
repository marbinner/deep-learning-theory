---
type: paper
title: "Gradient descent GAN optimization is locally stable"
authors: [Vaishnavh Nagarajan, J. Zico Kolter]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1706.04156"
summary: Analyzes simultaneous gradient descent on the generalized GAN objective, shows it is locally exponentially stable at good equilibria under conditions on the loss and curvature, and proposes a regularizer that restores stability.
review: draft
---

## What it shows

- The generalized GAN objective with a concave loss, and simultaneous gradient descent on both sets of parameters, is locally exponentially stable at an equilibrium point under Assumptions I–IV, with the rate governed by the eigenvalues of the Jacobian at the equilibrium (Theorem 3.1).
- Assumption I (the realizable case) requires the generator at equilibrium to match the data distribution and the discriminator to be zero on its support; the paper also gives a non-realizable version that requires the discriminator to be linear in its parameters. Assumption II requires the second derivative of the loss at zero to be negative and its first derivative nonzero. Assumption III is a curvature condition on two functions of the parameters at the equilibrium. Assumption IV requires the generators near equilibrium to have the same support as the data.
- The Wasserstein GAN, whose loss has a zero second derivative, can cycle around an equilibrium without converging under gradient descent (Appendix E), and the GAN objective is not convex-concave near equilibrium even for linear generator and discriminator pairs (Proposition 3.1 and Appendix B).
- A regularizer that adds the learning rate times the squared norm of the gradient of the objective with respect to the discriminator's parameters to the generator's update makes the system locally exponentially stable for any concave loss, provided the learning rate is small enough (Theorem 3.2); for WGAN the stability holds for any learning rate. The regularizer is closely related to unrolled GANs and empirically helps avert mode collapse.

## Limits

- The stability is local: it is stated around an equilibrium point and says nothing about what happens far from it, and the conditions (realizability, the all-zero discriminator, the curvature assumptions) are strong.
- The analysis is of the ODE limit of the updates ("ODE method"), and the paper appeals to standard stochastic approximation results to carry it to the discrete updates.
- The experiments are preliminary and small; they illustrate the regularizer on standard GANs and WGANs but do not test the conditions of the theorems.

## What this note holds

The text is arXiv's rendering of 1706.04156, whose own record carries no journal reference; the venue "Advances in Neural Information Processing Systems 30 (NIPS 2017)" comes from the proceedings page `https://papers.nips.cc/paper_files/paper/2017/hash/7e0a0209b929d097bd3e8ef30567a5c1-Abstract.html`, which lists the paper under that volume.