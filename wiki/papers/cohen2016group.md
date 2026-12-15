---
type: paper
title: "Group Equivariant Convolutional Networks"
authors: ["Taco S. Cohen", "Max Welling"]
year: 2016
venue: "Proceedings of the International Conference on Machine Learning (ICML)"
arxiv: "1602.07576"
summary: Introduces group equivariant convolutional networks, whose layers correlate feature maps with filters on a symmetry group, and shows that each layer commutes with the action of the group.
review: draft
---

## What it shows

- Defines correlation of feature maps with filters on a symmetry group and its first-layer version from the plane, and derives that both commute with the left action of the group (Section 6.1, Eq. (12)).
- Shows that pointwise nonlinearities commute with the group action (Eq. (15)), and that pooling over a subgroup commutes with it (Eq. (17)).
- Shows that an ordinary planar correlation is equivariant to translations (Eq. (8)) but not to rotations: rotating the input and then correlating equals correlating and then rotating, provided the filter is rotated back (Eq. (9), Appendix A).
- Reports experiments on rotated MNIST and on CIFAR-10 with the groups $p4$ and $p4m$ (Section 8).

## Limits

- The equivariance statements are computations for the layer types the paper defines; they are not a characterisation of which networks are equivariant.
- The groups treated in the experiments are discrete subgroups of the Euclidean group of the plane (they contain the infinite translation group of the square grid), and the feature maps are sampled on a square grid.
- The paper reports test errors of trained networks but does not state a sample-complexity result for the architectures.
