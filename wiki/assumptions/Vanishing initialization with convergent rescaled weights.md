---
type: assumption
summary: Multiplying the initial parameters by the inverse of a scale that tends to zero gives a vector that converges to a finite limit.
axis: initialization
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

For each $\varepsilon>0$, the initial parameters are $\theta_0=\varepsilon \xi(\varepsilon)$, where $\xi(\varepsilon)$ tends to a fixed finite vector as $\varepsilon\to 0$. The parameter dimension stays fixed in this limit.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.

## Remarks

[[Initialization at a vanishing scale]] uses one fixed vector at every scale. Here the vector may change with the scale. This allows two neurons to start with slightly different sizes even when their limiting growth times agree.

> [!notation]
> - $\xi$ — the starting parameters before multiplication by the initialization scale, with a subscript for one unit.
