---
type: paper
title: "Reconstruction of training samples from loss functions"
authors: [Akiyoshi Sannai]
year: 2018
venue: "arXiv preprint"
arxiv: "1805.07337"
summary: "Shows that the training loss of a ReLU network, known as a function of all weights, determines the training inputs up to a factor each, the number of layers and their widths, through the places where it has kinks."
review: draft
---

## What it shows

The setting is a fully connected ReLU network without biases, trained with the squared loss on a finite training set. The loss is known at every value of the weights.

- The loss is piecewise polynomial in the weights, and the surface that it forms is cut into pieces by polynomial equations (Theorem 2.1). Near each place where the surface is not smooth, this place is the zero set of the output of one unit in a linear network that keeps only the active units (Theorem 2.4).
- These polynomials factor in a way that can be read from the network: they split exactly at the layers in which a single unit is active (Theorem 2.8). So a factor that is linear in the weights is either a single weight or the input of a unit of the first hidden layer on one training example (Corollary 2.10). In the second case its coefficients are the entries of that example, up to a common factor.
- Hence the loss function determines each training input up to a factor that is not zero, the number of layers and the number of units in each layer (Theorem 1.1, and Theorem 2.11 in terms of the kinks alone). If one entry of an input is known, the whole input is known.
- One training input can be found up to a factor from finitely many points: one more than there are weights, all of them kinks and close to each other (Proposition 2.12).

## Limits

- The loss has to be known at all weights, or at least at all its kinks. One training run shows it only along one curve. The author speaks of "all possible learning processes".
- The theorems do not recover the labels, and the factors remain unknown. The weights are the argument of the loss here, so there are no weights to recover.
- Theorem 2.11 leaves out training inputs that are unit vectors. Theorem 1.1 does not repeat this condition.
- The argument uses the kinks of the activation. The author says that it extends to other piecewise linear activations and to a smooth penalty that is added to the loss, without a proof (Section 1.2). It does not apply to smooth activations.
- The algorithm for the reconstruction is described as theoretical and slow (Section 2.5), and the paper has no experiments. It is a preprint that calls itself work in progress, with proofs in a short appendix.
