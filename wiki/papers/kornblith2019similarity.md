---
type: paper
title: "Similarity of Neural Network Representations Revisited"
authors: ["Simon Kornblith", "Mohammad Norouzi", "Honglak Lee", "Geoffrey Hinton"]
year: 2019
venue: "International Conference on Machine Learning (ICML) 2019"
arxiv: "1905.00414"
summary: Introduces centered kernel alignment as a similarity index between neural network representations and uses it to relate layers across initializations, widths and datasets.
review: draft
---

## What it shows

- No similarity index that is invariant to invertible linear transformation can distinguish two representations of width $p$ when $p \geq n$, the number of examples: if the two activation matrices both have rank $n$, such an index gives the same value against any third representation (Theorem 1, proved in Appendix A). Canonical correlation analysis and the indexes built on it are of this kind.
- Comparing the representational similarity matrices of two layers instead of the layers themselves leads, with an inner product between those matrices, to the Hilbert-Schmidt independence criterion and, after normalization, to centered kernel alignment; with a linear kernel this is the RV coefficient (Section 3, Equations 1 to 4).
- On ten architecturally identical ten-layer convolutional networks trained from different initializations on CIFAR-10, CKA finds the architecturally corresponding layer with an accuracy of 99.3 (linear kernel) and 80.6 to 99.3 (RBF kernels), against 1.4 to 45.4 for CCA, SVCCA, PWCCA, linear regression and linear HSIC (Table 2, Figure 2).
- Wider networks learn more similar representations, and the similarity of earlier layers saturates at a smaller width than that of later layers (Section 6.2, Figure 6).
- Models trained on CIFAR-10 and CIFAR-100 develop similar representations in their early layers, and those representations require training: similarity with untrained networks is much lower (Section 6.3, Figure 7).

## Limits

- The evidence is a set of CKA measurements on CIFAR-10 and CIFAR-100 with VGG-like convolutional networks and, in Appendix F.1, transformers; the paper proves nothing about trained networks beyond Theorem 1, which is about indexes.
- The paper leaves open whether kernels other than the linear and RBF kernels are better for this analysis, and which weighting of the eigenvector inner products is appropriate (Section 7).
- A high CKA value is a summary: the paper shows in Section 6.4 that the subspace on which two representations agree is much lower-dimensional than the activations, about ten dimensions in the penultimate layer of its CIFAR-10 networks, which is the number of classes.
