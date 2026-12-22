---
type: paper
title: "Ensembles provably learn equivariance through data augmentation"
authors: ["Oskar Nordenfors", "Axel Flinth"]
year: 2024
venue: "arXiv preprint"
arxiv: "2410.01452"
doi:
summary: "Proves that the mean prediction of networks trained by minibatch SGD with random augmentation is exactly equivariant after any number of steps and at any width, if the architecture and the initialization respect the group."
review: draft
---

The text read here is the second version, from December 2025.

## What it shows

- Theorem 4.10, and Theorem 4.3 for gradient flow on fully augmented data: take networks whose space of admissible layers is closed under the action of a compact group, whose nonlinearities are equivariant and whose loss is invariant. Draw the initial weights from a distribution that the group does not change. Then the mean prediction over independent runs is equivariant at every step and for every input, at any width ([[The mean of networks trained by SGD with random augmentation is equivariant at every step]]).
- Proposition 4.11: the mean over finitely many runs is approximately equivariant on the orbit of an input. The number of runs needed grows with the variance of the predictions and with the logarithm of the size of the orbit. For an infinite orbit a covering number takes the place of the size (Proposition 4.12).
- Section 5.1: ensembles of up to 1000 small convolutional networks, trained on MNIST with quarter turns and tested on MNIST and on CIFAR-10, become more invariant as they grow. Networks whose filters have a support that quarter turns do not preserve do worse, but not much worse. So the experiments do not settle whether the condition on the architecture, which the theorem needs, is necessary.
- Section 5.1, second case: with rotations by multiples of 22.5 degrees no convolutional architecture meets the condition exactly. All ensembles are then clearly less invariant, and the one with full filters is the best of them.
- Section 5.2: ensembles of networks for point clouds with random rotations in three dimensions also become more invariant as they grow.

## Limits

- The theorem is about the mean over runs. It says that the distribution of the trained weights is symmetric, not that the weights of one network are.
- It says nothing about the error of the mean, and nothing about how the variance between runs, which decides the size of the ensemble, depends on the network or on training.
- The batches have to be independent of the weights, as in sampling with replacement. The source calls this an idealization (Remark 6).
- The augmentation has to draw from the group, so the group has to be known. The other two conditions ask for less. A fully connected network with Gaussian weights meets them for every group that acts by orthogonal matrices (Example 3.5 and Lemma 4.1).
