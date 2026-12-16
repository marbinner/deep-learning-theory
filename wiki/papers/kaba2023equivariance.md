---
type: paper
title: "Equivariance with Learned Canonicalization Functions"
authors: ["Sékou-Oumar Kaba", "Arnab Kumar Mondal", "Yan Zhang", "Yoshua Bengio", "Siamak Ravanbakhsh"]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning (ICML 2023), PMLR 202:15546–15566"
arxiv: "2211.06489"
summary: "Builds an equivariant model as a prediction function applied to a learned canonicalization of the input, proves universality, and shows empirically that learning it beats frozen and heuristic choices."
review: draft
---

## What it shows

- Section 3.2: the construction. An equivariant function is written as a prediction function applied to a canonicalized input, then mapped back by the counterpart of the canonicalization on the output: the equivariance holds for any prediction function when the canonicalization function is itself equivariant, Equation (2).
- Theorem 3.1 (partial canonicalization): for a subgroup `K` of `G`, if the canonicalization function is equivariant up to an element of `K` and the prediction function is `K`-equivariant, then the composition is `G`-equivariant; Theorem 3.2 treats the case where `K` is normal and `G` is a semidirect product. The subgroup lattice of `G` indexes a family of models between full canonicalization (`K` trivial) and equivariant architectures (`K = G`).
- Theorem 3.3 and Corollary 3.4 (universality): if the canonicalization functions are continuous and the prediction function is a universal approximator of `K`-equivariant functions, then the composition is a universal approximator of `G`-equivariant functions; with a multilayer perceptron as prediction function the construction is universal.
- Section 5.1, Table 1: on Rotated-MNIST, a learned canonicalization function with a CNN prediction function reaches 1.99% test error against 4.90% for the plain CNN, 2.41% for the order-4 version and 2.28% for the group-equivariant G-CNN (p4); frozen canonicalization and PCA canonicalization improve on the plain CNN but less than the learned one.
- Section 5.1, Table 2 (ablation): a CNN trained with random rotation augmentation reaches 3.30% error; freezing a learned canonicalization and retraining the prediction network from scratch reaches 2.05%, close to the end-to-end 1.99%, which the source reads as evidence that a meaningful canonicalization is learned rather than that the training merely augments the data.
- Sections 5.2–5.3: on N-body dynamics prediction and on ModelNet40 and ShapeNet point clouds, the learned canonicalization is competitive with or better than equivariant baselines and faster at inference; on ShapeNet the shallow linear canonicalization works well and the prediction network bottlenecks performance (Appendix H).

## Limits

- The equivariance of the construction is exact only insofar as the canonicalization function is exactly equivariant; a learned canonicalization function that is only approximately equivariant makes the composition only approximately equivariant, and the paper's theory assumes exact equivariance for its guarantees.
- The optimization-based implementation of the canonicalization (finding the group element that minimizes an energy) can get stuck in flat regions and performs worse than the direct approach on Rotated-MNIST (Section 5.1).
- The universality theorems say that the class of models can approximate every equivariant map; they say nothing about what training finds or about sample complexity.
- The claim that learning the canonicalization is better than a predefined heuristic is stated as the paper's main hypothesis and supported by its experiments; the experiments are on Rotated-MNIST, N-body systems and point clouds, not on large-scale image recognition.