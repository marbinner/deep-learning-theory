---
type: paper
title: "Mesoscopic learning dynamics of extensive-width neural networks"
authors: [Shu Zhou, Jean Barbier, Sebastian Goldt]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.23779"
doi:
summary: "Describes online learning of a two-layer network whose width grows with the input dimension by a few averages over its neurons, up to the time at which single neurons align with single neurons of the teacher."
review: draft
---

## What it shows

Teacher and student are two-layer networks of the same width $m$ with fixed output weights. The width and the input dimension $d$ grow together. The student is trained by online SGD with one fresh example for each step.

- The loss depends on the weights only through averages of powers of the overlaps between neurons (Section II.2).
- The student first learns the linear part of the teacher, in about $d$ steps, and then its quadratic part, in about $d^2$ steps. If the overlaps stay jointly Gaussian, two averages describe this phase ([[Before specialization two overlap statistics describe online learning at a width proportional to the input dimension]]).
- Single neurons align with single teacher neurons only after a number of steps that grows as the $r$-th power of the width up to logarithms, at the largest admissible learning rate. Here $r$ is the first degree above two in the activation ([[The specialization time of a network as wide as its input grows as a power set by the first higher Hermite coefficient]]).
- The way in which neurons specialize depends on the activation: ReLU neurons can align with the negative of a teacher neuron and stay there, tanh neurons cannot (Section III.3).

> [!notation]
> - $r$ — the first degree above two at which the activation has a nonzero Hermite coefficient.

## Limits

- The derivation is not a proof. It assumes that averages concentrate, that overlaps are jointly Gaussian, that the weights stay near the set where the low degrees are learned, and that the other neurons do not cancel the growth of an overlap on average (Eq. (35)).
- The inputs are isotropic, and all neurons of the teacher have the same weight. No power law of the loss is derived.
- The width of the student equals that of the teacher, and the output weights are fixed.
- After specialization the paper has no closed system of a few equations, only an ansatz that starts from an informed initialization (Fig. 12).
- Every step uses a fresh example, and the paper says that its time scales depend on this.
