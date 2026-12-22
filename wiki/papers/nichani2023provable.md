---
type: paper
title: "Provable Guarantees for Nonlinear Feature Learning in Three-Layer Neural Networks"
authors: ["Eshaan Nichani", "Alex Damian", "Jason D. Lee"]
year: 2023
venue: "NeurIPS 2023"
arxiv: "2305.06986"
summary: Proves that a three-layer network with a random first layer learns functions of a quadratic form from polynomially many samples, and that for one such function two-layer networks need super-polynomial width or weights.
review: draft
---

## What it shows

- Bounds the error of a three-layer network whose first layer is random, whose second layer takes one gradient step and whose output weights are then trained, for a general target. The bound is small when the target is a function of one variable applied to the target's average with the kernel of the first layer (Theorem 1).
- Applies this to a Lipschitz function of a quadratic form of the input, for inputs uniform on a sphere: of the order of $d^4$ samples suffice for an error that vanishes with the dimension $d$, and of the order of $d^2$ when the inner activation has no constant and no linear part (Theorem 3 and Corollary 1).
- Separates three layers from two on the positive part of such a form: the three-layer network learns it from polynomially many samples, and a two-layer network comes as close only with a width or a weight that is super-polynomial in the dimension (Theorem 4).
- Reports simulations in which a three-layer network needs fewer samples than a two-layer network with about as many parameters, with all layers trained by SGD with momentum in dimension $32$ (Appendix A, Figure 2).

## Limits

- The first layer is not trained, and the paper names the joint training of both hidden layers as open (Section 6).
- The bound for two layers is about approximation. That gradient descent on a two-layer network therefore needs super-polynomially many steps is argued in a remark, with a reference for the details (remark after Theorem 4).
- That two-layer networks need more samples for a polynomial of a quadratic form is a conjecture of the paper (Section 4.2).
- The inputs are uniform on a sphere in the results on quadratic forms, and the labels have no noise.
- This note follows version 3 of the preprint, whose bounds on the number of samples are better than those of the earlier versions (note on the first page of the paper).
