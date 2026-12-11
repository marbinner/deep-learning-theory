---
type: paper
title: "Few-Shot Learning via Learning the Representation, Provably"
authors: [Simon S. Du, Wei Hu, Sham M. Kakade, Jason D. Lee, Qi Lei]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2002.09434"
summary: Proves fast rates for few-shot learning through a shared representation, showing that all the samples of all source tasks can be pooled when the source tasks are diverse.
review: draft
---

## What it shows

- Studies a two-stage procedure: fit a shared representation together with one linear head per source task on T source tasks with n1 samples each, then freeze the representation and fit a linear head on n2 samples of a target task (Section 3).
- In the low-dimensional linear case, with a representation into k dimensions much smaller than d, proves a target excess risk that falls with the pooled number n1 T of source samples and with the target samples n2, and carries the dimension k of the representation in place of the ambient dimension d; it improves on the sample complexity of order d for learning the target task alone (Theorem 4.1).
- States the diversity of the source tasks as a spectral condition on the matrix of true task vectors, that its smallest singular value squared is at least of order T over k (Assumption 4.3), and lets source and target inputs have different covariances as long as each source covariance dominates the target one (Assumption 4.2).
- Extends the result to a general low-dimensional representation class with a complexity measure for the class (Theorem 5.1), to high-dimensional linear representations constrained in norm, where the gain depends on the intrinsic rank of the source task matrix (Theorem 6.1), and to two-layer ReLU networks (Theorem 7.1).

## Limits

The fast rate requires a well-specified common representation, a target covariance covered by each source covariance, and a number of samples per source task that grows with the ambient dimension and the number of tasks. The target task is handled by a head fitted by least squares on the representation learned from the source tasks; the paper does not analyse a target task whose head is trained jointly with the representation. The diversity condition is a spectral condition on the matrix of true task vectors.
