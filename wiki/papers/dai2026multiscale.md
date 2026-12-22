---
type: paper
title: "The Multiscale Single-Index Model: An MSE Analysis of Online SGD Dynamics"
authors: ["Gordon Dai", "Joan Bruna"]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2611.09682"
summary: Proves that online SGD on the squared loss recovers both filters of a target built in two levels from a number of samples linear in the patch size up to logarithms, from a favourable start of constant probability.
review: draft
---

## What it shows

- Studies the multiscale single-index model with two levels, trained on the squared loss rather than on the correlation of [[bruna2026multiscale]] (Sections 2 and 3.1).
- Proves weak recovery: with a step size of the order of the inverse of the patch size times its logarithm, both filters reach a constant overlap with the planted ones within a number of samples of the order of the patch size times its squared logarithm, from a start in which both overlaps are positive and of the usual size (Theorem 3.1 and Theorem D.17).
- Proves strong recovery: after a switch to a step size of the order of the inverse patch size, the overlaps come within any fixed distance of one after a further number of samples linear in the patch size and logarithmic in the accuracy (Theorem 3.1 and Theorem D.26).
- Gives the same two phases for the gradient flow of the population loss, in a time that is logarithmic in the patch size and in the accuracy (Lemma C.8 and Theorem C.16).
- Reports simulations with the normalized GELU activation: with two levels recovery takes roughly the patch size times its logarithm in samples; at one input dimension with two, three, four and six levels, both losses recover the filters reliably for two levels only, and beyond that the correlation loss still recovers them to a meaningful degree; and with the second Hermite polynomial as the activation, training makes no significant progress (Appendix A, Figures 2 to 4).

## Limits

- The theorem covers two levels. For more, the paper explains that the part of the gradient that carries the target is smaller than corrections that do not depend on the target, so that the sign of the change of an overlap is not determined by its first-order bounds (Section 4).
- The probability of the favourable start is bounded below by a constant that does not depend on the patch size, and is not close to one (Remark B.2 and Theorem D.17).
- The activation has a non-zero first Hermite coefficient at both levels, and the activation of the top level is bounded together with its first four derivatives (Appendix B, (A2) and (A3)). The GELU of the experiments is not bounded.
- The inputs are Gaussian, and the student has the architecture and the activations of the target (Section 3.1). The paper says there that its arguments extend to well-behaved product distributions of the inputs, and does not carry this out.
- Each level of the target has a scale of its own, which the paper calls an important limitation (Section 4).
