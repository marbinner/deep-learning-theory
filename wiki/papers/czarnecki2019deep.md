---
type: paper
title: "A Deep Neural Network's Loss Surface Contains Every Low-dimensional Pattern"
authors: [Wojciech Marian Czarnecki, Simon Osindero, Razvan Pascanu, Max Jaderberg]
year: 2019
venue: "arXiv preprint"
arxiv: "1912.07559"
summary: "Proves that for any data the loss of a large enough network has a section of given low dimension on which it looks like any given pattern, because the network can compute the pattern from its first biases."
review: draft
---

## What it shows

- **Theorem 1.** Let a smooth and bounded pattern on a cube of dimension $z$ be given, and any training set. Then a large enough network has a section through the space of its weights, of dimension $z$, on which the training loss equals the pattern up to a constant and a small error. The error is the mean of the square over the cube.
- **The proof.** Set the weights of the first layer to zero. Then the network does not see the input. Its output depends only on the biases of the first layer, and $z$ of them are the coordinates of the section. The other layers are chosen such that the loss as a function of these biases is the pattern. This is possible because networks approximate all functions.
- **Theorem 2.** The section can also be chosen such that the network at the lowest point of the pattern has nearly the smallest possible loss.
- **Transfer.** The patterns of Theorem 1 appear also for other data with the same distribution of labels, for example on a test set (Observation 1).

## Limits

- The pattern is in one section through the landscape. The theorems say nothing about the loss next to the section. So they do not describe training, which can leave the section.
- The weights outside of the section are chosen for the pattern, and the network has to be large enough for it.
- What is said here was read in version 2 on arXiv, of January 2020, all of it.

> [!notation]
> - $z$ — the dimension of the pattern.
