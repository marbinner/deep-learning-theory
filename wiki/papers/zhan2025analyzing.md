---
type: paper
title: "Analyzing the Role of Permutation Invariance in Linear Mode Connectivity"
authors: [Keyao Zhan, Puheng Li, Lei Wu]
year: 2025
venue: "International Conference on Artificial Intelligence and Statistics (AISTATS) 2025"
arxiv: "2503.06001"
summary: Computes the loss barrier modulo permutation between global minima of a two-layer ReLU teacher-student model, proves it falls to zero at rate O(m^-1/2) with the student width, and locates its peak at twice the teacher width.
review: draft
---

## What it shows

- Analyzes linear mode connectivity modulo permutation for two-layer ReLU student networks trained to fit a two-layer ReLU teacher with orthonormal weight vectors, on inputs uniform on the unit sphere, under a uniform-distribution assumption on which of the teacher-width-plus-one neuron types each global-minimum neuron takes (Assumption 3).
- Characterizes the global minima manifold (Lemma 2, from Lin et al. 2024): every student neuron has a single nonzero coordinate and the nonzero entries of each column sum to one, so a solution is described by a type vector and a simplex value per neuron.
- Proves that the expected fraction of neurons that two global minima can match tends to one as the student width grows with the teacher width fixed (Theorem 5), and that the limiting overlap, as the two widths grow together, is smallest when the student width approaches twice the teacher width.
- Proves that the barrier between two such minima, after the permutation of its Algorithm 1, tends to zero at rate $O(m^{-1/2})$ as the student width grows (Theorem 6), under a further assumption that the matched fraction of each type is the same constant in both solutions. The exponent of the rate has no input dimension in it — the paper's "independent of the input dimension", set against the $\tilde{O}(m^{-1/(2d+4)})$ bound of [[entezari2022role]] — while the constant of the proved bound carries the teacher width and the matched fraction, and the paper's simulation shows the barrier moving with the input dimension at fixed widths (Figure 11).
- Simulates the barrier for minima found by gradient descent and for minima sampled uniformly from the manifold, and finds it peaks when the student width is twice the teacher width and then falls to zero (Figure 2), with a double descent in which the first descent appears in the under-realization regime where the student is narrower than the teacher, as the student width approaches the teacher width, and the second occurs once the student width exceeds twice the teacher width (Figure 4); experiments on MNIST with four-layer MLPs show the same peak (Section 6).
- Observes that gradient descent with a large learning rate finds sparse solutions, with a phase transition in the sparsity as the learning rate grows (Section 5), and that sparsity lowers the permuted barrier.

## Limits

The theory is for global minima of a two-layer ReLU teacher-student model with orthonormal teacher weights and inputs on the unit sphere, and the rate $O(m^{-1/2})$ is proved under Assumption 3, which the paper attempts to validate by simulation while noting that the distribution pattern is not stable across learning rates, the student width $m$, the teacher width and the input dimension (Appendix B.2), plus the further uniform matching proportion; the input dimension enters only through the simulations, which show the barrier moving with it at fixed widths (Figure 11). The barrier of Theorem 6 is between two points that both lie on the global minima manifold; the paper does not prove the barrier between two trained networks that are not global minima. The MNIST experiments use a permutation search of Ainsworth et al. and Benzing et al., not Algorithm 1.
