---
type: definition
kind: quantity
assumes: ["[[Real-valued labels]]", "[[Squared loss]]"]
summary: The reduction in expected half squared loss when one neuron is added to a fixed background.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Write $g$ for the sum of the other neurons and $\chi$ for the signed contribution of the neuron being assessed, including its output weight. Assume square integrability of both functions and the real label. With [[Population risk|population risk]] for half the [[Squared loss|squared loss]], define the **gain** at these weights by

$$\Delta(g,\chi)=R(g)-R(g+\chi)
=\mathbb E[(y-g(x))\chi(x)]-\tfrac12\mathbb E[\chi(x)^2].$$

The expectation is over a fresh pair, with the weights held fixed. A positive gain means that removing the neuron would increase the loss. The empirical gain replaces the expectation by an average over the specified sample.

> [!notation]
> - $g$, $\chi$ — background predictor and one neuron's contribution.
> - $\Delta$ — reduction in population loss from including that contribution.

## Derivation

Expand the difference of the two squares at the same input and label and take expectations. The square of the residual without the neuron cancels. No weights are refitted. The gain can differ from the change in loss over a training interval because the other neurons can move during that interval.
