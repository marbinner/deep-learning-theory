---
type: paper
title: "Specialization of softmax attention heads: insights from the high-dimensional single-location model"
authors: [Margarita Sagitova, O. Duranthon, Lenka Zdeborová]
year: 2026
venue: "arXiv preprint"
arxiv: "2603.03993"
summary: "Follows the heads of a softmax attention layer trained by SGD on a single-location task in high dimension: first all heads learn the same direction, then they specialize one hidden direction after another."
review: draft
---

## What it shows

- Studies one attention layer whose heads are averaged with equal weights, trained on fresh batches to find the one token of a sequence that carries a signal. The signal is a random combination of a fixed number of hidden directions (Section II).
- Proves that, when the token dimension grows and everything else stays fixed, training is described by a gradient flow for a fixed number of overlaps (Propositions III.1 and III.2).
- Describes two phases. In a time of order one all heads learn the mean signal and stay identical up to small fluctuations (Proposition III.3); after a time logarithmic in the dimension they separate and learn the other directions (Proposition III.4, whose argument is only partly rigorous).
- Conjectures that the time of the second phase, divided by the logarithm of $\sqrt d$ over the initial norm of the attention vectors, converges to a deterministic number (Conjecture III.1), with supporting simulations.
- Finds that the heads learn the hidden directions one after another, in the order of the eigenvalues of the covariance of the signal, and that the plain softmax heads learn mixtures of directions where a Bayes-inspired activation learns single directions (Result III.1).
- Proves that averaged softmax heads stay a fixed distance from the Bayes risk when opposite signals are both likely, whatever the number of heads, and that heads which use the size of their response do not (Section IV). Superfluous heads can be pruned at the end of training (Appendix E.4).

## Limits

- One layer, no value matrix, no output projection and no residual connection; the task is a stylized one, as the authors say in their discussion.
- The specialization time is argued for a signal of small mean and a small initialization, and the step from a centred to a non-centred signal is stated as a belief (Appendix A).
- That superfluous heads hurt is particular to this setting: the authors point to in-context linear regression, where redundant heads are asymptotically harmless.
