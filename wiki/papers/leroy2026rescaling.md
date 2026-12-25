---
type: paper
title: "Rescaling shapes the geometry and dynamics of learning in ReLU networks"
authors: [Pierrick Leroy, Marco Nurisso, Francesco Vaccarino]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.06200"
summary: "In a network with a homogeneous activation, the balance that gradient flow conserves at each hidden neuron limits how fast the larger side of the neuron can turn, for any architecture."
review: draft
---

## What it shows

The network may have any architecture without cycles, and its activation is positively homogeneous of degree one, as the ReLU is. The balance of a hidden neuron is the squared norm of its incoming weights minus that of its outgoing weights. Gradient flow conserves it. The larger side is the incoming weight vector when the balance is positive and the outgoing one when it is negative. Theorem numbers are those of the PDF.

- **Theorem 5**, the speed limit: over any stretch of gradient flow, the elapsed time multiplied by the decrease of the loss is at least a constant times a sum over the hidden neurons. Each neuron adds the absolute value of its balance times the square of the angle that the direction of its larger side has swept. The constant is $1$ when no edge leads from a neuron of negative balance to one of positive balance, and $1/2$ otherwise.
- **Corollary 6**: when the loss is non-negative, the larger side of a neuron keeps its direction for times much shorter than the absolute balance divided by the loss at the start.
- **Theorem 1**: a parameter can be rescaled to a prescribed balance at every hidden neuron in exactly one way, for every choice of the balances, if and only if every hidden neuron has a non-zero incoming weight and a non-zero outgoing weight.
- **Propositions 6 and 7**, on a neuron whose incoming or outgoing weights are all zero: it stays dead when its balance is zero. When its balance is positive it revives at a rate proportional to the balance.
- In a teacher-student experiment with ReLU networks no trajectory violated the bound of Theorem 5.

## Limits

- The bound is for gradient flow. Finite steps, momentum, adaptive methods and weight decay break the conservation law on which it rests.
- It says nothing about the smaller side of a neuron, or about a neuron of zero balance.
- It is a lower bound on the time. It does not say that the direction turns that fast.
- The HTML rendering on arXiv counts all statements together. There the speed limit is Theorem 25 and the corollary is Corollary 26.
