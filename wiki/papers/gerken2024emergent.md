---
type: paper
title: "Emergent Equivariance in Deep Ensembles"
authors: ["Jan E. Gerken", "Pan Kessel"]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024)"
arxiv: "2403.03103"
summary: "Proves that an infinite-width deep ensemble trained with data augmentation over a whole finite group is equivariant at every training time on every input, though its individual members are not, and bounds the deviation for finite ensembles."
review: draft
---

## What it shows

- Section 4 and Theorem 5.1: the neural tangent kernel $\Theta$ and the neural network Gaussian process kernel of a network trained on the squared loss transform under the representation of a finite group acting on the inputs as the kernel evaluated on transformed inputs equals the representation acting on both arguments; for a multilayer perceptron, whose kernels have no spatial axes, this is invariance of the kernels.
- Section 5, Lemma 5.2: with data augmentation over a finite group, the action of every group element on the training set is a permutation, and that permutation commutes with any matrix-valued analytic function of the Gram matrices of the neural tangent kernel and of the neural network Gaussian process kernel and of their inverses, up to the representation acting on the kernel's spatial axes.
- Section 5, Theorem 5.3 (the main theorem): under the paper's assumptions — a finite group with representations on the input and output spaces, data augmentation over the whole group, architectures of convolutional, fully-connected, flattening and local aggregation layers, and the squared loss — the distribution of large-width ensemble members is equivariant: the expected ensemble output obeys the equivariance relation for the group's representations on the input and output spaces, at every training time, for every input, and hence also at initialization and off the data manifold. The individual members are generically not equivariant: the equivariance is emergent.
- Section 6, Lemma 6.1: the Monte-Carlo estimate of the deep ensemble from a finite number of members stays within a deviation of the exact ensemble output with high probability once the number of members exceeds an explicit bound in the closed-form output variance of the infinite-width Gaussian.
- Section 6, Lemma 6.2: for a continuous symmetry group approximated by a finite subgroup with a discretization error, an ensemble of networks with Lipschitz derivatives trained on the subgroup deviates from invariance under any group element by at most the discretization error times a constant independent of the group element. The paper notes that with randomly drawn augmentations the statement holds at best in expectation, and that finite-width corrections are not controlled.
- Section 7: numerical experiments on the 5x5 Ising model with the four rotations of the lattice (the ensemble mean deviates from invariance by about 0.8% out of distribution for large ensembles and widths, against 82% for individual members), on FashionMNIST augmented by the cyclic groups of order 4, 8 and 16 (the ensemble prediction becomes more invariant as the number of members grows; with augmentation over the group of order 16, over 90% of sampled continuous rotations leave the prediction unchanged), and on histological images; a table compares an ensemble of 100 members with an equivariant E2CNN and a canonicalized model on an orbit-same-prediction measure, at par.

## Limits

- The equivariance theorem is stated for a finite group and for data augmentation over the whole group; the continuous case enters only through the discretization bound of Lemma 6.2, and the random-augmentation case is not controlled by it.
- The theorem is about the exact deep ensemble, the expectation over initializations, in the infinite-width limit; a finite ensemble deviates from it by the bound of Lemma 6.1, and finite-width corrections to the neural tangent kernel limit are named as beyond the paper's scope.
- The result says nothing about what the ensemble's error is: it is a statement about the symmetry of the predictor, not about its risk, and the paper does not compare its accuracy with that of an equivariant architecture except in the tables of Section 7, where the comparison is empirical.
- The individual members are not equivariant, and the paper gives no statement about how equivariant a single trained network is; the empirical study of learned equivariance in single networks is left to other work (Bruintjes, Motyka & van Gemert 2023).