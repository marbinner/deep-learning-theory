---
type: assumption
summary: "The output weight exceeds the first input weight, both are positive, their product exceeds one, and the second input weight starts at one."
axis: initialization
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Optimizer-dependent implicit bias]]", "[[Step size and solution selection]]"]
review: draft
---

In a bias-free two-layer linear network with two inputs and one hidden unit, initialize the output weight and the weight on the first input coordinate to positive numbers. The former is larger than the latter and their product exceeds one. Set the weight on the second coordinate to one.

## Remarks

Equal factors would stay equal under the symmetric squared-error update on the first coordinate. A product already equal to one would fit the example before the first update.
