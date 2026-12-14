---
type: assumption
summary: All trainable weights start independently with the same centred Gaussian distribution, whose standard deviation may depend on width.
axis: initialization
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

For a deterministic $\varepsilon>0$ the starting weights are independent draws from $\mathcal{N}(0,\varepsilon^2)$. Use the same $\varepsilon$ in every layer. It may vary with the width. For a neuron with incoming weights and one outgoing weight, write the starting vector as $\varepsilon\xi_j$, with the outgoing weight first.

> [!notation]
> - $\varepsilon$ — common standard deviation of the initial weights.
> - $\xi_j$ — vector of independent standard normals for unit $j$, before multiplication by the common scale.

## Remarks

This allows scales outside a pure power of width, such as $\sqrt{\log(m)/m}$. It imposes no width limit by itself.
