---
type: paper
title: "Which Training Methods for GANs do actually Converge?"
authors: [Lars Mescheder, Andreas Geiger, Sebastian Nowozin]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning, PMLR 80:3481-3490"
arxiv: "1801.04406"
summary: Shows that unregularized GAN training can fail to converge on the Dirac-GAN, where both distributions are point masses, and that zero-centered gradient penalties restore local convergence to the equilibrium manifold.
review: draft
---

## What it shows

- The Dirac-GAN is a one-parameter generator and one-parameter linear discriminator against a point mass at the origin; the gradient vector field has its only equilibrium at zero with purely imaginary eigenvalues, every integral curve stays on a circle around it, and simultaneous gradient descent increases the squared norm of the iterates monotonically (Definition 2.1, Lemmas 2.2–2.4).
- Alternating gradient descent on the Dirac-GAN has eigenvalues on the unit circle up to a threshold of its step-size parameter and outside the unit circle above it; the paper reports stable cycles in experiments (Lemma 2.5 and Figure 2(b)).
- Instance noise and zero-centered gradient penalties on the discriminator's input gradient move the Dirac-GAN equilibrium eigenvalues into the left half-plane; for a zero-centered penalty all equilibrium eigenvalues have negative real part for any positive penalty coefficient, so simultaneous and alternating gradient descent converge locally for small learning rates (Lemmas 3.2 and 3.3).
- WGAN and WGAN-GP with a fixed finite number of discriminator updates per generator update do not converge locally on the Dirac-GAN, and consensus optimization does converge locally there (Lemmas 3.1, C.3 and C.4).
- For general GANs, under a realizable equilibrium, a loss with nonzero first derivative and negative second derivative at zero, and regularity assumptions on the manifolds of equivalent generator and discriminator parameterizations, simultaneous and alternating gradient descent with either of two simplified zero-centered gradient penalties converge locally to the product of those manifolds at least linearly (Theorem 4.1).

## Limits

- The counterexample is one-dimensional with a point-mass data distribution and a linear discriminator; the source presents it as prototypical for data concentrated on lower-dimensional manifolds, not as a theorem about every neural GAN.
- The convergence theorem is local: it assumes a realizable equilibrium and regularity of the reparameterization manifolds, and it does not show global convergence or give a rate beyond linear.
- The positive results on instance noise, zero-centered penalties and consensus optimization are local stability statements around the Nash equilibrium; instance noise is analyzed only on the Dirac-GAN, and consensus optimization can introduce spurious attracting points in larger problems.
- The experiments train image models on several datasets and compare regularizers, but they do not test the assumptions of Theorem 4.1.

## What this note holds

The title, authors and year are from the PMLR proceedings page `https://proceedings.mlr.press/v80/mescheder18a.html`, and the identifier is arXiv `1801.04406`; the arXiv record gives the journal reference "International Conference on Machine Learning 2018". The text read is arXiv's rendering, first version 2018-01-13 and latest version 2018-07-31.
