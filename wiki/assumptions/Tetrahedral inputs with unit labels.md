---
type: assumption
summary: The sample consists of the four unit vectors at the corners of a regular tetrahedron in three dimensions, each with label one.
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

The entire training sample consists of four inputs

$$x_1=\frac{(1,1,1)}{\sqrt{3}},\quad x_2=\frac{(1,-1,-1)}{\sqrt{3}},\quad x_3=\frac{(-1,1,-1)}{\sqrt{3}},\quad x_4=\frac{(-1,-1,1)}{\sqrt{3}},$$

each with $y_i=1$ and each given equal weight.

## Remarks

The orientation of the tetrahedron fixes the coordinates used to describe the weights. The four inputs and their negatives are the eight candidate directions in [[At leading order an activation of multiplicity three or more can condense onto more than twice its multiplicity orientations|the leading-order calculation]].
