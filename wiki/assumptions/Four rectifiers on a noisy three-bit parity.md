---
type: assumption
summary: Four trainable rectifiers start along the positive-product vertices of a three-dimensional cube with noisy parity labels.
assumes: ["[[Zero readout and hidden biases for an odd target]]", "[[Noisy three-bit parity]]", "[[Rectifiers initialized at four positive parity vertices]]", "[[Gradient descent (definition)]]", "[[Fixed finite width]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]"]
review: draft
---

Use [[Noisy three-bit parity]] with [[Rectifiers initialized at four positive parity vertices]] in the setup of [[Zero readout and hidden biases for an odd target]]. Use [[Gradient descent (definition)|full-batch gradient descent]] with $\eta=4$ on the same sample of $n$ pairs, updating all parameters simultaneously. Keep dimension and [[Fixed finite width|width]] fixed as the sample count varies.

## Remarks

This is an experiment about starting to learn a specified target. The design uses its symmetry in the initialization. There is no unknown support to identify here.
